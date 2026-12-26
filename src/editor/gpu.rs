use super::draw::{Canvas, Vertex};

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    atlas: wgpu::Texture,
    mapped: wgpu::Texture,
    spaces: wgpu::Texture,
    colors: wgpu::Buffer,
    binding: wgpu::BindGroup,
    previous: wgpu::BindGroup,
    lighting: wgpu::Buffer,
    buffer: wgpu::Buffer,
    depth: Option<wgpu::Texture>,
    pub format: wgpu::TextureFormat,
}

pub struct Display {
    pub gpu: Gpu,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl Display {
    pub fn new(instance: &wgpu::Instance, surface: wgpu::Surface<'static>) -> Result<Self, String> {
        let adapter = Gpu::adapter(instance, Some(&surface))?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("No surface configuration")?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|f| !f.is_srgb())
        {
            config.format = format;
        }
        config.width = 0;
        Ok(Self {
            gpu: Gpu::new(adapter, config.format)?,
            surface,
            config,
        })
    }

    pub fn present(&mut self, canvas: &mut Canvas, size: [u32; 2]) {
        if size.contains(&0) {
            return;
        }
        if [self.config.width, self.config.height] != size {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.gpu.device, &self.config);
        }
        use wgpu::CurrentSurfaceTexture::*;
        let frame = match self.surface.get_current_texture() {
            Success(f) => f,
            Suboptimal(f) => {
                self.config.width = 0;
                f
            }
            Lost | Outdated => {
                self.config.width = 0;
                return;
            }
            _ => return,
        };
        self.gpu.draw(canvas, &frame.texture);
        self.gpu.queue.present(frame);
    }
}

impl Gpu {
    pub fn adapter(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface>,
    ) -> Result<wgpu::Adapter, String> {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: surface,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())
    }
    pub fn new(adapter: wgpu::Adapter, format: wgpu::TextureFormat) -> Result<Self, String> {
        use wgpu::*;
        let (device, queue) = pollster::block_on(
            adapter.request_device(&DeviceDescriptor {
                required_limits: Limits::downlevel_defaults()
                    .using_resolution(adapter.limits())
                    .using_alignment(adapter.limits()),
                ..Default::default()
            }),
        )
        .map_err(|e| e.to_string())?;
        let code = concat!(
            include_str!("styles.wgsl"),
            "\n",
            include_str!("scene.wgsl"),
            "\n",
            include_str!("ui.wgsl")
        )
        .replace("// RPG_COLOR_GRADES", crate::rpg_color::GRADE_WGSL)
        .replace("// RPG_OUTPUT", crate::rpg_color::OUTPUT_WGSL)
        .replace("SRGB = false", &format!("SRGB = {}", format.is_srgb()));
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("First Light"),
            source: ShaderSource::Wgsl(code.into()),
        });
        let pipeline=device.create_render_pipeline(&RenderPipelineDescriptor{
            label:Some("Editor"),layout:None,
            vertex:VertexState{module:&module,entry_point:Some("vertex"),compilation_options:Default::default(),
                buffers:&[Some(VertexBufferLayout{
                    array_stride:size_of::<Vertex>() as u64,step_mode:VertexStepMode::Vertex,
                    attributes:&vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Uint32,4=>Float32,5=>Uint8x4]
                })]},
            primitive:Default::default(),
            depth_stencil:Some(DepthStencilState {
                format:TextureFormat::Depth32Float,depth_write_enabled:Some(true),depth_compare:Some(CompareFunction::LessEqual),
                stencil:Default::default(),bias:Default::default()
            }),
            multisample:Default::default(),
            fragment:Some(FragmentState{module:&module,entry_point:Some("fragment"),compilation_options:Default::default(),
                targets:&[Some(ColorTargetState{format,blend:Some(BlendState::ALPHA_BLENDING),write_mask:ColorWrites::ALL})]}),
            multiview_mask:None,cache:None,
        });
        let atlas = device.create_texture(&TextureDescriptor {
            label: Some("Artwork and glyphs"),
            size: Extent3d {
                width: super::ART_WIDTH,
                height: super::ATLAS_HEIGHT,
                depth_or_array_layers: 1,
            },
            format: TextureFormat::Rgba8Unorm,
            dimension: TextureDimension::D2,
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
        });
        // Keep the editor skin independent of the editable world atlas.
        use wgpu::util::DeviceExt;
        let chrome = image::load_from_memory(include_bytes!("../../assets/first-light-ui.png"))
            .map_err(|e| e.to_string())?
            .into_rgba8();
        let chrome = device.create_texture_with_data(
            &queue,
            &TextureDescriptor {
                label: Some("First Light skin"),
                size: Extent3d {
                    width: chrome.width(),
                    height: chrome.height(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            chrome.as_raw(),
        );
        let lighting = device.create_buffer(&BufferDescriptor {
            label: Some("Scene lighting"),
            size: size_of::<super::lighting::Lighting>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mapped = device.create_texture(&TextureDescriptor {
            label: Some("Recolored artwork"),
            size: Extent3d {
                width: super::ART_WIDTH,
                height: super::direction::END,
                depth_or_array_layers: 1,
            },
            format: TextureFormat::Rgba8Unorm,
            dimension: TextureDimension::D2,
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
        });
        let colors = device.create_buffer(&BufferDescriptor {
            label: Some("Project colors"),
            size: size_of::<super::colors::Uniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let spaces = device.create_texture(&TextureDescriptor {
            label: Some("Walkable height intervals"),
            size: Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 2 * super::LIMIT as u32 + 1,
            },
            format: TextureFormat::R32Uint,
            dimension: TextureDimension::D2,
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
        });
        let binding = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&atlas.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: lighting.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(
                        &chrome.create_view(&Default::default()),
                    ),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(
                        &mapped.create_view(&Default::default()),
                    ),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: colors.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: BindingResource::TextureView(
                        &spaces.create_view(&Default::default()),
                    ),
                },
            ],
        });
        // Bind an existing texture until a transition actually needs a snapshot.
        let previous = previous_view(&device, &pipeline, &chrome);
        let buffer = vertices(&device, 65536);
        Ok(Self {
            device,
            queue,
            pipeline,
            atlas,
            mapped,
            spaces,
            colors,
            previous,
            binding,
            lighting,
            buffer,
            depth: None,
            format,
        })
    }

    pub fn draw(&mut self, canvas: &mut Canvas, target: &wgpu::Texture) {
        use wgpu::*;
        if let Some(mut source) = canvas.capture.take() {
            let snapshot = self.device.create_texture(&TextureDescriptor {
                label: Some("Outgoing map"),
                size: target.size(),
                format: self.format,
                dimension: TextureDimension::D2,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
                mip_level_count: 1,
                sample_count: 1,
                view_formats: &[],
            });
            // Complete the source with its own palette and light uniforms before
            // updating the same buffers for the incoming map.
            source.uploads.append(&mut canvas.uploads);
            self.draw_frame(&mut source, &snapshot);
            canvas.poses.refresh();
            self.previous = previous_view(&self.device, &self.pipeline, &snapshot);
        }
        self.draw_frame(canvas, target);
    }

    fn draw_frame(&mut self, canvas: &mut Canvas, target: &wgpu::Texture) {
        use wgpu::*;
        self.queue
            .write_buffer(&self.colors, 0, bytemuck::bytes_of(&canvas.colors));
        let uploads = canvas
            .uploads
            .drain(..)
            .map(|(x, y, img)| (&self.atlas, x, y, img))
            .chain(
                canvas
                    .mapped_pixels
                    .take()
                    .map(|img| (&self.mapped, 0, 0, img)),
            );
        let uploads: Vec<_> = uploads.collect();
        let poses = canvas.poses.uploads().flat_map(|(x, y, raw, mapped)| {
            std::iter::once((&self.atlas, x, y, raw))
                .chain(mapped.map(|img| (&self.mapped, x, y, img)))
        });
        for (texture, x, y, pixels) in uploads
            .iter()
            .map(|(t, x, y, img)| (*t, *x, *y, img))
            .chain(poses)
        {
            self.queue.write_texture(
                TexelCopyTextureInfo {
                    origin: Origin3d { x, y, z: 0 },
                    ..texture.as_image_copy()
                },
                pixels.as_raw(),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pixels.width() * 4),
                    rows_per_image: None,
                },
                Extent3d {
                    width: pixels.width(),
                    height: pixels.height(),
                    depth_or_array_layers: 1,
                },
            );
        }
        if !canvas.spaces.is_empty() {
            self.queue.write_texture(
                self.spaces.as_image_copy(),
                bytemuck::cast_slice(&canvas.spaces),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: Some(64),
                },
                Extent3d {
                    width: 64,
                    height: 64,
                    depth_or_array_layers: (canvas.spaces.len() / 4096) as u32,
                },
            );
        }
        if let Some(scene) = &canvas.lighting {
            self.queue
                .write_buffer(&self.lighting, 0, bytemuck::bytes_of(scene));
        }
        let bytes = bytemuck::cast_slice(&canvas.vertices);
        if self.buffer.size() < bytes.len() as u64 {
            self.buffer = vertices(&self.device, bytes.len().next_power_of_two() as u64);
        }
        self.queue.write_buffer(&self.buffer, 0, bytes);
        let size = target.size();
        if self.depth.as_ref().is_none_or(|d| d.size() != size) {
            self.depth = Some(self.device.create_texture(&TextureDescriptor {
                label: Some("Depth"),
                size,
                format: TextureFormat::Depth32Float,
                dimension: TextureDimension::D2,
                usage: TextureUsages::RENDER_ATTACHMENT,
                mip_level_count: 1,
                sample_count: 1,
                view_formats: &[],
            }));
        }
        let depth = self
            .depth
            .as_ref()
            .unwrap()
            .create_view(&Default::default());
        let view = target.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.025,
                            g: 0.065,
                            b: 0.1,
                            a: 1.,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.set_bind_group(0, &self.binding, &[]);
            pass.set_bind_group(1, &self.previous, &[]);
            pass.draw(0..canvas.vertices.len() as u32, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }
}

fn previous_view(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    image: &wgpu::Texture,
) -> wgpu::BindGroup {
    use wgpu::*;
    device.create_bind_group(&BindGroupDescriptor {
        label: Some("Transition source"),
        layout: &pipeline.get_bind_group_layout(1),
        entries: &[BindGroupEntry {
            binding: 0,
            resource: BindingResource::TextureView(&image.create_view(&Default::default())),
        }],
    })
}

fn vertices(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Editor vertices"),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
