struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) mode: u32,
    @location(3) @interpolate(flat) base: f32,
}

@vertex fn vertex(@location(0) p: vec4f, @location(1) uv: vec2f,
                  @location(2) c: vec4f, @location(3) mode: u32, @location(4) base: f32) -> Vertex {
    return Vertex(p, uv, c, mode, base);
}

@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(2) var chrome: texture_2d<f32>;
struct Colors {
    grade: array<array<vec4f,8>,17>,
    bounds: array<vec4f,16>,
    flags: vec4u,
    output_params: vec4u,
    output_table: array<vec4f,256>,
}
@group(0) @binding(3) var mapped: texture_2d<f32>;
@group(0) @binding(4) var<uniform> colors: Colors;
@group(1) @binding(0) var previous: texture_2d<f32>;
const SRGB = false;

// Row zero is the style. Subsequent rows are event effects.
fn fx_param(row: i32, col: i32) -> vec4f {
    return colors.grade[row][col];
}
// RPG_COLOR_GRADES

fn output_swatch(i: u32) -> vec4f { return colors.output_table[i]; }
// RPG_OUTPUT

fn scene_output(rgb: vec3f, pixel: vec2f) -> vec4f {
    return vec4f(output_pixels(rgb,vec2u(pixel),colors.output_params,colors.flags.z),1.);
}

fn artwork(uv: vec2i, source: vec3f) -> vec3f {
    var art = source;
    if colors.flags.x != 0u { art = textureLoad(mapped, uv, 0).rgb; }
    if colors.flags.y != 0u { art = grade_pixels(art, 1u); }
    return art;
}

fn event_color(base:vec3f, p:vec2f,sky:bool,kind:u32)->vec3f {
    var rgb=base;
    for(var i=0u;i<colors.flags.w;i++){
        let bounds=colors.bounds[i];
        let d=abs(p-bounds.xy);
        if bounds.z<0. || (!sky && max(d.x,d.y)<=bounds.z && (bounds.w==0. || kind>WALL_Z)) {
            rgb=grade_pixels(rgb,i+2u);
        }
    }
    return rgb;
}

@fragment fn fragment(v: Vertex) -> @location(0) vec4f {
    let normal = cross(dpdy(v.color.xyz),dpdx(v.color.xyz));
    var c = v.color;
    if v.mode == 20u {
        // A sampled sRGB attachment is already linear here.
        let xy = vec2i(v.uv * vec2f(textureDimensions(previous)));
        return vec4f(textureLoad(previous,xy,0).rgb,c.a);
    }
    if v.mode == 16u {
        c *= textureLoad(chrome, vec2i(floor(v.uv)), 0);
    } else if v.mode == 17u {
        // The lower left of the sheet holds a repeating slate texture.
        let tile = vec2i(floor(v.uv)) % vec2i(128);
        c *= textureLoad(chrome, tile + vec2i(0, 96), 0);
    } else if v.mode == 19u {
        if scene.sky.x!=0. && scene.forward.w==0. {c=vec4f(sky_color(v.uv,v.pos.xy),1.);}
        c = scene_output(event_color(c.rgb,vec2f(0.),true,v.mode), v.pos.xy);
    } else if v.mode >= FLOOR {
        let uv = vec2i(floor(v.uv));
        let raw = textureLoad(atlas, uv, 0);
        let art = artwork(uv, raw.rgb);
        if v.mode == 18u {
            c *= vec4f(art, raw.a);
        } else {
            if raw.a < 0.5 { discard; }
            c = scene_output(event_color(shade(v.color.xyz, v.mode, art, raw.rgb, v.color.w, v.pos.xy,v.base,normal),v.color.xz,false,v.mode), v.pos.xy);
        }
    } else if v.mode == 1u {
        c *= textureLoad(atlas, vec2i(floor(v.uv)), 0);
    }
    if v.mode == 2u {
        let d = length(v.uv);
        c.a *= max(0.,1.-d) * max(0.,1.-d);
    }
    if SRGB {
        c = vec4f(select(c.rgb / 12.92, pow((c.rgb + 0.055) / 1.055, vec3f(2.4)), c.rgb > vec3f(0.04045)), c.a);
    }
    return c;
}
