struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) mode: u32,
    @location(3) @interpolate(flat) base: f32,
    @location(4) @interpolate(flat) terrain: vec4u,
}

@vertex fn vertex(@location(0) p: vec4f, @location(1) uv: vec2f,
                  @location(2) c: vec4f, @location(3) mode: u32, @location(4) base: f32,
                  @location(5) terrain: vec4u) -> Vertex {
    return Vertex(p, uv, c, mode, base, terrain);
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

fn ground_noise(p: vec2i) -> f32 {
    var h = bitcast<u32>(p.x) * 0x9e3779b1u + bitcast<u32>(p.y) * 0x85ebca77u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    return f32(h >> 16u) / 65536.;
}

// North, east, south, west. Pick the closest eligible edge at a corner.
// Work in world texels so moving the camera never changes the pattern.
fn terrain_uv(p: vec2f, edges: vec4u, original: vec2i) -> vec2i {
    let local = fract(p + 0.5);
    let dist = vec4f(local.y, 1. - local.x, 1. - local.y, local.x);
    var reach = 0.20;
    var side = 0u;
    var tile = 0u;
    for (var i = 0u; i < 4u; i++) {
        if edges[i] != 0u && dist[i] < reach {
            tile = edges[i];
            side = i;
            reach = dist[i];
        }
    }
    if tile == 0u { return original; }
    let size = select(32, 16, (tile & 128u) != 0u);
    let pixel = vec2i(floor((p + 0.5) * f32(size)));
    // Vary the outline along the bank, then scatter individual grains
    // around it. The lattice spans tile boundaries, even at negative coords.
    let along = select(pixel.y, pixel.x, (side & 1u) == 0u);
    let cross = select(pixel.x, pixel.y, (side & 1u) == 0u);
    let knot = vec2i(along >> 2u, cross >> 3u);
    let t = f32(along & 3) * 0.25;
    let contour = mix(ground_noise(knot), ground_noise(knot + vec2i(1, 0)), t);
    let fleck = ground_noise(pixel);
    let depth = (floor(reach * f32(size)) + 0.5) / f32(size);
    if depth > 0.145 * contour + 0.115 * fleck - 0.015 { return original; }
    let cell = vec2i(16 + i32(tile & 15u), 2 + i32((tile >> 4u) & 7u));
    // Sample the interior strip. Wrapping across the far edge would stamp
    // the opposite border of a painted trail onto the next tile.
    let inward = array<vec2f, 4>(vec2f(0., 1.), vec2f(-1., 0.), vec2f(0., -1.), vec2f(1., 0.));
    return cell * size + vec2i((local + 0.25 * inward[side]) * f32(size));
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

// Broken bands in world space, with the same occlusion, flicker and
// lamp colours as the banks. The glint follows the view across the water.
fn water_color(p: vec3f, depth: f32, exposure: f32, pixel: vec2f) -> vec3f {
    let view = select(normalize(p-scene.eye_count.xyz),scene.forward.xyz,scene.forward.w>0.);
    let day = scene.sky.y;
    let t = floor(scene.time*10.)*0.1;
    let pos = floor(p.xz*32.)/32.;
    let row = ground_noise(vec2i(0, i32(pos.y*32.)));
    let fleck = ground_noise(vec2i(floor(pos*vec2f(6.,32.)+vec2f(row*7.,0.))));
    let swell = sin(21.*pos.y+2.2*sin(3.*pos.x+1.3*t)+2.5*t);
    let ripple = 0.55*fleck+0.22*row+0.23*(0.5+0.5*swell);
    let grazing = 1.-abs(view.y);
    var color = mix(vec3f(0.11,0.42,0.44),vec3f(0.025,0.16,0.25),smoothstep(0.,1.1,depth));
    color *= (0.57+0.56*day)*(0.62+ripple*0.72);
    let dusk = max(0.,1.-abs(day-0.34)*3.);
    let sky = mix(vec3f(0.35,0.62,0.87),vec3f(1.,0.58,0.3),0.68*dusk);
    color += sky*(0.04+0.18*grazing+0.36*smoothstep(0.72,0.93,ripple));
    color += vec3f(0.25,0.36,0.36)*(1.-smoothstep(0.,0.12,depth))*fleck;
    color *= exposure;
    for(var i=0u; i<u32(scene.eye_count.w); i++){
        let lamp=scene.lights[i];
        let source=lamp.position_radius.xyz;
        let delta=source-p;
        let distance=length(delta);
        let reach=lamp.position_radius.w*1.55;
        if delta.y<=0. || distance>=reach {continue;}
        let side=abs(delta.x*view.z-delta.z*view.x+(row-0.5)*1.3+(fleck-0.5)*0.85);
        let shine=1.-smoothstep(0.1,2.85,side);
        let strength=(1.-smoothstep(reach*0.38,reach,distance))*lamp.color_power.w*scene.lighting.x;
        if !visible(source.xz,p.xz,source.y,p.y) {continue;}
        let flash=smoothstep(0.56,0.82,ripple);
        color+=lamp.color_power.rgb*strength*(0.08+shine*(0.23+1.9*flash));
    }
    color=floor(color*48.)/48.;
    if scene.style!=0u {
        return stylize(Surface(color,color,FLOOR,1.,1.,1.,0.,view,pixel),vec3f(0.3*day),vec3f(0.),vec3f(0.));
    }
    return color;
}

@fragment fn fragment(v: Vertex) -> @location(0) vec4f {
    let normal = cross(dpdy(v.color.xyz),dpdx(v.color.xyz));
    var c = v.color;
    if v.mode == 21u {
        // Plan uses the same two triangles and waterline as the scene.
        let d=v.color;
        let nw=d.x+(d.y-d.x)*v.uv.x+(d.z-d.x)*v.uv.y;
        let se=d.w+(d.z-d.w)*(1.-v.uv.x)+(d.y-d.w)*(1.-v.uv.y);
        let depth=select(se,nw,v.uv.x+v.uv.y<=1.);
        if depth<=0. { discard; }
        c=mix(vec4f(0.15,0.77,0.79,0.72),vec4f(0.035,0.34,0.59,0.92),smoothstep(0.,1.,depth));
    } else if v.mode == 20u {
        // A sampled sRGB attachment is already linear here.
        let xy = vec2i(v.uv * vec2f(textureDimensions(previous)));
        return vec4f(textureLoad(previous,xy,0).rgb,c.a);
    } else if v.mode == 16u {
        c *= textureLoad(chrome, vec2i(floor(v.uv)), 0);
    } else if v.mode == 17u {
        // The lower left of the sheet holds a repeating slate texture.
        let tile = vec2i(floor(v.uv)) % vec2i(128);
        c *= textureLoad(chrome, tile + vec2i(0, 96), 0);
    } else if v.mode == 19u {
        if scene.sky.x!=0. && scene.forward.w==0. {c=vec4f(sky_color(v.uv,v.pos.xy),1.);}
        c = scene_output(event_color(c.rgb,vec2f(0.),true,v.mode), v.pos.xy);
    } else if v.mode == 12u {
        if v.color.w <= 0. { discard; }
        c = scene_output(event_color(water_color(v.color.xyz,v.color.w,v.base,v.pos.xy),v.color.xz,false,v.mode),v.pos.xy);
    } else if v.mode >= FLOOR {
        let original = vec2i(floor(v.uv));
        var uv = original;
        if any(v.terrain != vec4u(0u)) {
            uv = terrain_uv(v.color.xz, v.terrain, original);
        }
        var raw = textureLoad(atlas, uv, 0);
        // Transparent replacement artwork must not punch holes in a neighbour.
        if raw.a < 0.5 && any(uv != original) {
            uv = original;
            raw = textureLoad(atlas, uv, 0);
        }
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
