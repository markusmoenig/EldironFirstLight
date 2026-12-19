// Alternate scene shaders. Only the 3D pass uses these styles.
const CLASSIC = 1u;
const GOTHIC = 2u;
const STORYBOOK = 3u;
const WOODCUT = 4u;


struct Surface {
    art: vec3f,
    source: vec3f, // Material classification precedes palette and grade changes.
    kind: u32,
    brightness: f32,
    ao: f32,
    distance: f32,
    edge: f32,
    world: vec3f,
    screen: vec2f,
}

fn luma(c: vec3f) -> f32 {
    return dot(c, vec3f(0.28, 0.57, 0.15));
}

// A sixteen-ink palette with shared darks. Dither between adjacent
// shades of stone, patinated copper and warm wood at a fixed pixel scale.
fn classic(s: Surface, light: vec3f, fire: vec3f) -> vec3f {
    let p = vec2u(s.screen / max(1.,round(scene.pixel_size * scene.classic.x)));
    let pattern = array<f32, 4>(0.125, 0.625, 0.875, 0.375);
    let step = pattern[(p.x & 1u) + 2u*(p.y & 1u)] * scene.classic.y;
    let base = luma(s.art);
    let warm = s.source.r > s.source.b*1.25 || smoothstep(0.10,0.95,light.r-light.b) > step;
    let green = (light.b > light.r+0.05 || s.distance > 6.) && !warm && s.kind != ACTOR;
    let falloff = select(1., mix(1.,0.71,scene.air.w), s.distance > 5.5 && s.kind <= WALL_Z);
    let contrast = (base - 0.14) * 1.5 * scene.classic.z + 0.09;
    let tone = contrast * (0.46 + 0.54*s.ao) * s.brightness * falloff
             * select(0.83,0.61,s.kind == FLOOR);
    let energy = min(luma(light), 1.2) + luma(fire);
    let value = tone + 0.21 * energy + select(0.,0.13,s.kind >= DOOR);
    var index = u32(clamp(floor(value*5.0 + step*0.78), 0., 5.));
    if warm {
        index = u32(clamp(floor(value*6. + step*0.78), 0., 6.));
        if index > 0u { index += 5u; }
    } else if green && index > 0u {
        index = min(15u, 11u+index);
    }
    if scene.classic.w < 6. && index != 0u {
        let start = select(select(0u,5u,warm),11u,green);
        let count = select(select(5.,6.,warm),4.,green);
        let bands = min(count, scene.classic.w-1.);
        let reduced = round(f32(index-start)*bands/count);
        index = select(0u,start+u32(round(reduced*count/bands)),reduced>0.);
    }
    return scene.inks[index].rgb;
}

// Blackened stone, pale silhouettes, pools of crimson and low rolling fog.
fn gothic(s: Surface, light: vec3f, fire: vec3f, halo: vec3f) -> vec3f {
    let gray = luma(s.art);
    let stone = pow(gray, 1.45 * scene.paint.x) * s.ao * s.brightness;
    let subject = s.kind >= DOOR;
    let base = scene.inks[0].rgb * select(0.64, 1.88, subject);
    let red = max(0.,light.r - light.b*0.55);
    let blood = scene.inks[1].rgb;
    let glow = blood * (1.9*red + halo.r) + vec3f(1.,0.58,0.35) * max(0.,red-1.35);
    let silver = scene.inks[2].rgb;
    let lit = stone * (base + glow + silver * light.b) * mix(1.,0.77 + 0.46*grain(s.world),scene.surface.y);
    let depth = saturate(smoothstep(4.5,10.,s.distance / scene.air.y)*scene.air.x);
    let fog = silver * (0.42 - 0.15*s.world.y) * (0.91 + 0.16*grain(s.world*0.13));
    let haze = mix(lit, fog, depth * select(1.,0.56,subject));
    let rim = max(0.,1. - scene.air.z*select(0.83,0.45,subject)*smoothstep(0.025,0.32,s.edge));
    return (haze + blood*halo.r*0.48 + fire*vec3f(1.6,0.76,0.56))*rim;
}

// Cel shading with lavender shadows, cream highlights and mint distance.
fn storybook(s: Surface, light: vec3f, fire: vec3f, halo: vec3f) -> vec3f {
    let wood = s.source.r > 1.2*s.source.b;
    let ink = scene.inks[0].rgb;
    let shadow = select(scene.inks[1].rgb,scene.inks[2].rgb,wood);
    var paint = select(scene.inks[3].rgb,scene.inks[4].rgb,wood);
    if s.kind == FLOOR { paint = scene.inks[5].rgb; }
    if s.kind == ACTOR { paint = scene.inks[6].rgb; }
    let peach = scene.inks[7].rgb;
    let sun = smoothstep(0.0,0.32,light.r)*scene.paint.w;
    let side = 0.79 + 0.20 * clamp(s.world.y+0.65,0.,1.);
    let level = luma(s.art) * s.brightness * (0.48 + 0.52*s.ao)
              * select(side+0.43*sun,1.14,s.kind>=DOOR) * scene.paint.y;
    var stops = vec3f(0.31,0.50,0.68);
    if scene.paint.z != 1. { stops = mix(vec3f(0.13,0.31,0.56),stops,scene.paint.z); }
    var color = mix(ink, shadow, smoothstep(0.13,stops.x,level));
    color = mix(color,paint,smoothstep(0.31,stops.y,level));
    color = mix(color,peach,smoothstep(0.56,stops.z,level));
    let tint = mix(vec3f(0.97,0.99,1.),vec3f(1.22,0.98,0.76),sun);
    let mist = saturate(smoothstep(4.6,11.,s.distance/scene.air.y)*scene.air.x)*select(0.88,0.32,s.kind>=DOOR);
    return mix(color*tint, scene.inks[8].rgb,mist) + halo*0.38 + fire;
}

// A two-ink print. Cut bright areas out of dark ink using a second family
// of crossing strokes in the shadows. Screen space keeps line widths even.
fn woodcut(s: Surface, light: vec3f, fire: vec3f, halo: vec3f) -> vec3f {
    var p = s.screen / scene.pixel_size;
    if scene.print.x != 1. || scene.print.z != 0. {
        p = (p * scene.print.y + vec2f(-p.y,p.x)*scene.print.z) / scene.print.x;
    }
    let wobble = sin(p.y*0.32 + sin(p.x*0.14))*0.20;
    let a = abs(fract((p.x + p.y*0.64 + wobble)/2.15)-0.5)*2.;
    let b = abs(fract((p.x - p.y*0.87 - wobble)/2.4)-0.5)*2.;
    let base = luma(s.art)*s.brightness * (0.27 + 0.73*s.ao);
    let subject = s.kind >= DOOR;
    let falloff = select(mix(1.,1. - 0.91*smoothstep(4.5,8.0,s.distance),scene.air.w),1.,subject);
    let value = base * (select(0.78,1.04,subject) + 0.29*min(luma(light),1.)) + luma(fire+halo*0.24);
    let tone = smoothstep(0.12,0.72,value*falloff-scene.print.w);
    let mark = (a < tone*1.72 && b*scene.details.x < 0.36 + tone*0.72) || tone > 0.87;
    return select(scene.inks[0].rgb,scene.inks[1].rgb,mark);
}

fn stylize(s: Surface, light: vec3f, fire: vec3f, halo: vec3f) -> vec3f {
    switch scene.style {
        case CLASSIC: { return classic(s,light,fire); }
        case GOTHIC: { return gothic(s,light,fire,halo); }
        case STORYBOOK: { return storybook(s,light,fire,halo); }
        case WOODCUT: { return woodcut(s,light,fire,halo); }
        default: { return s.art; }
    }
}
