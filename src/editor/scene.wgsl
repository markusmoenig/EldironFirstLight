// Shared by the editor and Play. Colors are authored in the same display
// space as the pixel-art atlas. The UI shader handles the target encoding.
struct Lamp {
    position_radius: vec4f,
    color_power: vec4f,
}
struct Lighting {
    eye_count: vec4f,
    forward: vec4f,
    sky: vec4f, // outdoors, daylight, time angle, heading
    style: u32,
    pixel_size: f32,
    layers: u32, time: f32,
    lights: array<Lamp, 16>,
    rows: array<vec4u, 64>,
    lighting: vec4f, // lamps, contact shadows, halo, falloff
    air: vec4f, // fog strength, reach, vignette, depth fade
    surface: vec4f, // ambient, grain, mortar, gloss
    classic: vec4f, // pixel size, dither, contrast, shade count
    paint: vec4f, // gothic darkness, band exposure, softness, sunlight
    print: vec4f, // spacing, angle cosine and sine, threshold
    details: vec4f, // crosshatch, floor bounce
    inks: array<vec4f,16>,
}
@group(0) @binding(1) var<uniform> scene: Lighting;

const FLOOR = 3u;
const CEILING = 4u;
const WALL_X = 5u;
const WALL_Z = 6u;
const DOOR = 7u;
const ACTOR = 8u;
const PROP = 9u;
const EMITTER = 10u;
const OUTLINE = 11u;
const SOLID = 13u;

@group(0) @binding(5) var spaces: texture_2d_array<u32>;

// Both ends of the ray segment must fit in the SAME interval. A light
// cannot pass through a floor slab even in the same horizontal cell.
fn clear_span(cell:vec2i, a:f32,b:f32,contact:bool)->bool {
    let eye=scene.eye_count.xz;
    let xy=cell-vec2i(sign(eye)*floor(abs(eye)+0.5))+vec2i(32);
    if any(vec2u(xy)>=vec2u(64)){return false;}
    let lo=min(a,b)*8.+2047.99;
    let hi=max(a,b)*8.+2048.01;
    for(var i=0u;i<scene.layers;i++){
        let v=textureLoad(spaces,xy,i32(i),0).r;
        if v!=0u && f32(v&4095u)<=lo+0.02 && f32((v>>12u)&4095u)>=hi-0.02 {
            return !contact || (v&0x1000000u)!=0u;
        }
    }
    return false;
}

fn cell_flag(cell: vec2i, offset: u32, height:f32) -> bool {
    if scene.layers>0u{return clear_span(cell,height,height,offset==2u);}
    let eye = scene.eye_count.xz;
    let origin = vec2i(sign(eye) * floor(abs(eye) + 0.5));
    let index = vec2u(cell - origin + vec2i(32));
    if any(index >= vec2u(64)) { return false; }
    let bits = scene.rows[index.y][offset + (index.x >> 5u)];
    return (bits & (1u << (index.x & 31u))) != 0u;
}

// Grid traversal from the lamp center. Stop just inside the receiving
// surface so the wall itself never shadows its lit face.
fn visible(source: vec2f, dest: vec2f,sy:f32,dy:f32) -> bool {
    var entry=sy;
    var cell = vec2i(round(source));
    let end = vec2i(floor(dest + 0.5));
    let delta = dest - source;
    let step = vec2i(sign(delta));
    let stride = 1.0 / max(abs(delta), vec2f(0.00001));
    var edge = stride * 0.5;
    // The longest diagonal of a radius-10 light crosses at most 15 cells.
    for (var i = 0; i < 16; i++) {
        if scene.layers>0u {
            let exit_y=mix(sy,dy,min(1.,min(edge.x,edge.y)));
            if !clear_span(cell,entry,exit_y,false){return false;}
            entry=exit_y;
        }
        if all(cell == end) { return true; }
        let axis = edge <= edge.yx;
        cell += select(vec2i(0), step, axis);
        edge += select(vec2f(0.), stride, axis);
        if scene.layers==0u && !cell_flag(cell, 0u,0.) { return false; }
    }
    return false;
}

fn crevice(p: vec2f,height:f32) -> f32 {
    let cell = vec2i(floor(p + 0.5));
    let local = p - vec2f(cell);
    let dir = vec2i(sign(local));
    let edge = smoothstep(vec2f(0.12), vec2f(0.53), abs(local));
    let x = select(edge.x, 0., cell_flag(cell + vec2i(dir.x, 0), 0u,height));
    let z = select(edge.y, 0., cell_flag(cell + vec2i(0, dir.y), 0u,height));
    return (1. - 0.55*x) * (1. - 0.55*z);
}

// World-locked flecks preserve a crisp grain as the camera moves.
fn grain(p: vec3f) -> f32 {
    let q = fract(floor(p * 48. + 0.01) * vec3f(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}

// The horizon is world-locked, so the skyline follows both pitch and yaw.
fn sky_color(uv: vec2f, pixel: vec2f) -> vec3f {
    let tilt = scene.forward.y;
    let forward = sqrt(max(0.,1.-tilt*tilt));
    let yaw = scene.sky.w;
    let local = normalize(vec3f(uv.x,tilt-uv.y*forward,forward+uv.y*tilt));
    let direction = vec3f(local.x*cos(yaw)+local.z*sin(yaw),local.y,local.z*cos(yaw)-local.x*sin(yaw));
    let ray = floor(direction*300.)/300.;
    let t = scene.sky.z;
    let day = scene.sky.y;
    let dusk = 4.*day*(1.-day);
    let alt = max(0.,ray.y);
    let horizon = mix(mix(vec3f(0.12,0.18,0.29),vec3f(0.98,0.89,0.69),day),vec3f(1.,0.54,0.27),dusk);
    let top = mix(vec3f(0.022,0.045,0.12),vec3f(0.18,0.44,0.62),day);
    var sky = mix(horizon,top,smoothstep(0.,0.75,alt));
    let noise = grain(ray*6.27);
    let sun = normalize(vec3f(sin(t),-0.4*cos(t),0.9));
    let orbit = select(sun,vec3f(-sun.x,-sun.y,sun.z),cos(t)>0.);
    let light = vec3f(0.97*orbit.x-0.243*orbit.z,orbit.y,0.97*orbit.z+0.243*orbit.x);
    let d = distance(ray,light);
    sky += vec3f(0.36,0.27,0.18)*exp(-d*7.)*(day+dusk);
    if noise>0.996 && alt>0.12 { sky += vec3f(0.63)*(1.-day); }
    if d<0.048 {sky=mix(vec3f(0.82,0.91,1.),vec3f(1.,1.,0.84),day);}
    let u = atan2(ray.x,ray.z);
    let ridge = 0.13+0.04*sin(11.*u)+0.025*sin(21.*u)+0.015*sin(45.*u)+0.009*sin(99.*u);
    if ray.y<ridge {sky=mix(vec3f(0.08,0.12,0.2),vec3f(0.44,0.57,0.61),day);}
    if ray.y<0.05+0.034*sin(16.*u)+0.009*sin(171.*u) {
        sky=mix(vec3f(0.035,0.08,0.13),vec3f(0.24,0.39,0.38),day);
    }
    sky = floor(sky*32.+noise*0.8)/32.;
    if scene.style!=0u {
        return stylize(Surface(sky,sky,PROP,1.,1.,1.,0.,ray,pixel),vec3f(0.3*day),vec3f(0.),vec3f(0.));
    }
    return sky;
}

fn shade(p: vec3f, kind: u32, art: vec3f, source: vec3f, brightness: f32, screen: vec2f,base:f32,face:vec3f) -> vec3f {
    let local_y=p.y-base;
    if kind == OUTLINE { return scene.inks[0].rgb; }
    let iso = scene.forward.w > 0.;
    let offset = p - scene.eye_count.xyz;
    let distance = select(max(length(offset), 0.001), 42., iso);
    let ray = select(offset/distance, scene.forward.xyz, iso);
    let eye = select(scene.eye_count.xyz, p - ray*distance, iso);
    var n = -ray;
    var ambient = vec3f(0.23, 0.40, 0.54);
    var ao = 1.;
    var albedo = art;
    if kind <= WALL_Z {
        if kind == WALL_X { n = vec3f(-sign(ray.x), 0., 0.); }
        if kind == WALL_Z { n = vec3f(0., 0., -sign(ray.z)); }
        if kind == FLOOR {
            ambient = vec3f(0.19, 0.42, 0.54);
            n = vec3f(0., 1., 0.);
            if scene.sky.x>0. && abs(face.y)>0.0000000001 {
                n = normalize(face * sign(face.y));
            }
            let local = fract(p.xz + 0.5) - 0.5;
            if cell_flag(vec2i(floor(p.xz + 0.5)), 2u,base) {
                ao *= 0.15 + 0.85 * smoothstep(0.12, 0.5, length(local));
            }
        } else if kind == CEILING {
            // A vaulted underside slopes continuously from jamb to crown.
            n = vec3f(0., -1., 0.);
            if abs(face.y)>0.0000000001 { n = normalize(face * -sign(face.y)); }
            ambient = vec3f(0.46, 0.43, 0.52);
            let beam = abs(fract(p.x * 0.5) - 0.5);
            if local_y > 1.49 {
                ao *= 0.37 + 0.63 * smoothstep(0.05, 0.18, beam);
            }
        } else {
            ao *= 1. - 0.57 * smoothstep(0.54, 1.02, abs(local_y - 0.25) / 1.25);
        }
        // On walls sample along the wall face, ignoring its own cell boundary.
        ao *= crevice(p.xz + n.xz * 0.5,base);
        albedo *= mix(1., 0.78 + 0.26 * grain(p) + 0.18 * grain(p * 0.25), scene.surface.y);
        // Deepen the mortar without crushing the coolest shadow tones.
        albedo *= mix(1., 0.77 + 0.30 * smoothstep(0.13, 0.73, source.g), scene.surface.z);
    } else if kind == ACTOR {
        ambient = vec3f(0.94, 1.15, 1.22);
    } else {
        ambient = vec3f(0.80, 0.82, 0.96);
        if kind == SOLID && dot(face,face)>0. {
            n=normalize(face)*select(1.,-1.,dot(face,ray)>0.);
            ambient*=0.82+0.18*n.y-0.14*n.x;
        }
        if kind == PROP || kind == DOOR || kind == SOLID {
            albedo *= 0.82 + 0.34 * smoothstep(-1., -0.2, local_y);
        }
        ao = 0.62 + 0.38 * smoothstep(-1., -0.74, local_y);
    }

    var direct = vec3f(0.);
    var halo = vec3f(0.);
    var emission = vec3f(0.);
    for (var i = 0u; i < u32(scene.eye_count.w); i++) {
        let lamp = scene.lights[i];
        let at = lamp.position_radius.xyz;
        let delta = at - p;
        let d2 = dot(delta, delta);
        let radius = lamp.position_radius.w;
        let power = lamp.color_power.w * scene.lighting.x;
        let tint = lamp.color_power.rgb;

        // Integrate a small luminous core along the visible part of the
        // eye ray. The first opaque fragment cuts it off, including doors.
        let projected = dot(at - eye, ray);
        let along = clamp(projected, 0., distance);
        let miss = at - eye - ray * along;
        let m2 = dot(miss, miss);
        if m2 < 0.64 && projected > 0. {
            let fade = 1. - smoothstep(0., 0.38, projected - distance);
            halo += tint * power * fade * (0.35 * exp(-m2 * 10.) + 0.50 * exp(-m2 * 95.));
        }
        if d2 >= radius * radius { continue; }
        if kind == EMITTER && length(delta.xz) < 0.45 && (scene.layers == 0u || abs(delta.y) < 1.5) {
            let core = smoothstep(0.42, 0.80, source.g);
            let fire = smoothstep(0.45, 0.95, source.r);
            let flame = fire * (1. - smoothstep(0.04, 0.34, abs(delta.y)));
            emission += power * (tint * flame + core * vec3f(1., 0.94, 0.55));
            direct += tint * power * 0.55 * smoothstep(-0.74, -0.14, -delta.y);
            continue;
        }
        let cosine = dot(n, delta) * inverseSqrt(d2 + 0.001);
        if kind <= WALL_Z && cosine <= 0. { continue; }
        var receiver = p.xz + 0.01 * n.xz;
        if kind == DOOR {
            receiver += 0.52 * n.xz;
            if cosine <= 0. { continue; }
        }
        if !visible(at.xz, receiver,at.y,p.y) { continue; }
        let cutoff = max(0., 1. - d2 / (radius * radius));
        let diffuse = select(0.75, 0.24 + 0.76 * max(0., cosine), kind <= WALL_Z || kind == SOLID);
        let energy = power * cutoff * cutoff * diffuse * 4.6 / (1. + d2 * 2.0 * scene.lighting.w);
        let bounce = select(1., 2.2 * scene.details.y, kind == FLOOR);
        direct += (tint * tint * 0.58 + tint * 0.60) * energy * bounce;
        if kind == FLOOR && (scene.style == 0u || scene.style == GOTHIC) {
            let reflected = reflect(ray, n);
            let spec = max(0., dot(reflected, normalize(delta)));
            let shine = pow(spec, 6.) * cutoff * cutoff * power;
            direct += tint * shine * (1.1 + 2.0 * grain(p)) * scene.surface.w;
        }
    }
    // Styles share occlusion and the actual lamp contributions. Evaluate
    // them before First Light's ambient light, fog and falloff are applied.
    if scene.lighting.y != 1. { ao = max(0., mix(1., ao, scene.lighting.y)); }
    halo *= scene.lighting.z;
    // Parallel rays have no angular vignette or perspective falloff.
    let radial = length(offset.xz);
    let edge = select(1. - dot(ray, scene.forward.xyz),0.0025*radial*radial,iso);
    let fog_distance = select(distance, radial*0.54,iso);
    if scene.sky.x>0. {
        let day=scene.sky.y;
        let sunset=4.*day*(1.-day);
        let sun=mix(vec3f(1.12,1.07,0.94),vec3f(1.36,0.65,0.33),sunset);
        let light=mix(vec3f(0.19,0.29,0.49),sun,day);
        direct*=1.-day*0.55;
        var side=select(1.,0.74,kind==WALL_X);
        if kind==SOLID {
            let sun_dir=normalize(vec3f(sin(scene.sky.z)-0.42,max(0.24,-cos(scene.sky.z)),0.72));
            side=0.74+0.45*max(0.,dot(n,sun_dir));
        }
        if kind==FLOOR {
            let sun_dir=normalize(vec3f(sin(scene.sky.z)-0.42,max(0.24,-cos(scene.sky.z)),0.72));
            side *= mix(1.,clamp(1.+0.86*(dot(n,sun_dir)-sun_dir.y),0.45,1.32),day);
        }
        if scene.style==0u {
            let grass=select(vec3f(1.),vec3f(0.78,0.93,0.85),kind==FLOOR);
            let outside=light*grass*side*scene.inks[0].rgb*scene.surface.x;
            let lit=albedo*(outside+direct)*ao*brightness+emission+halo;
            let haze=mix(vec3f(0.04,0.09,0.16),vec3f(0.5,0.62,0.63),day);
            let mist=saturate(scene.air.x*0.76*smoothstep(4.,17.,fog_distance/scene.air.y));
            return mix(lit,haze,mist)*(1.-0.24*scene.air.z*smoothstep(0.08,0.4,edge));
        }
        direct+=light*0.25;
        let s=Surface(art*light,source,kind,brightness*side,ao,fog_distance,edge,vec3f(p.x,local_y,p.z),screen);
        return stylize(s,direct,emission,halo);
    }
    if scene.style != 0u {
        let s = Surface(art, source, kind, brightness, ao, fog_distance, edge, vec3f(p.x,local_y,p.z), screen);
        return stylize(s, direct, emission, halo);
    }
    ambient *= scene.inks[0].rgb * scene.surface.x;
    if iso { ambient *= 1.28; direct *= 1.15; }
    let lit = albedo * (ambient + direct) * ao * brightness + emission;
    // Keep the foreground clear. Cold mist gathers low in distant rooms.
    let depth = max(fog_distance / scene.air.y - 3.6, 0.);
    let mist = 1. - exp(-depth * depth * 0.034 * scene.air.x);
    let haze = scene.inks[1].rgb * (0.81 - 0.34 * local_y);
    let vignette = 1. - 0.48 * scene.air.z * smoothstep(0.04, 0.41, edge);
    return (mix(lit, haze, mist) + halo * (1. - 0.65 * mist)) * vignette;
}
