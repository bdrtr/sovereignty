// The game's water (src/view/water.rs), a surface the engine lights through its G-buffer as it
// lights its own materials. Each vertex brings the water's colour there, shallow to deep, in its
// vertex colour, how far it is from the shore, metres, in its texture's u, and in its v whether it
// is a river's (1) or the sea's (0). Here: a few crossing swells ripple the normal as the time goes,
// so the sun glints and moves on it; on the sea a line of foam breaks on the shore and bands of it
// run in after; a river only frets a thin line along its banks. A handful of sines a fragment, on
// every tier.

#import gizmo::surface::{Surface, SurfaceInput}
#import gizmo::material::{standard_surface}

// The swells: their direction (x, z), how many waves a metre (times 2π) and how high their slope.
const SWELLS: u32 = 4u;

// The slope of the swells' sum at `p` (world x, z) at time `t`.
fn slope(p: vec2<f32>, t: f32) -> vec2<f32> {
    var waves = array<vec4<f32>, 4>(
        vec4<f32>(0.8, 0.6, 1.1, 0.05),
        vec4<f32>(-0.5, 0.866, 1.7, 0.035),
        vec4<f32>(0.2, -0.98, 2.6, 0.025),
        vec4<f32>(-0.92, -0.39, 3.7, 0.018),
    );
    var g = vec2<f32>(0.0);
    for (var i = 0u; i < SWELLS; i++) {
        let w = waves[i];
        let phase = dot(w.xy, p) * w.z - t * (0.9 + 0.35 * f32(i));
        g += w.xy * w.z * w.w * cos(phase);
    }
    return g;
}

fn material_surface(input: SurfaceInput) -> Surface {
    var s = standard_surface(input);
    let g = slope(input.world_position.xz, input.time);
    s.N = normalize(vec3<f32>(-g.x, 1.0, -g.y));
    // Foam: the line on the shore, and on the sea bands running in to it over the first metres out.
    let out = input.uv.x;
    let sea = 1.0 - step(0.5, input.uv.y);
    let edge = 1.0 - smoothstep(mix(0.04, 0.15, sea), mix(0.3, 0.7, sea), out);
    let bands = sea * smoothstep(0.82, 1.0, sin(out * 2.6 + input.time * 1.4)) * (1.0 - smoothstep(0.6, 3.2, out));
    let foam = clamp(edge + 0.55 * bands, 0.0, 1.0);
    s.albedo = mix(s.albedo, vec3<f32>(0.86, 0.9, 0.9), foam);
    s.base_color = s.albedo;
    s.roughness = mix(0.14, 0.85, foam);
    s.metallic = 0.0;
    return s;
}
