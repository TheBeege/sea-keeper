// Poseidon's one custom material: StandardMaterial plus procedural motion (swim waves, sway,
// pulsing, waving arms, drifting snow) in the vertex stage, and glow plus caustic light in the
// fragment stage. Meshes made in `art::meshgen` carry two extra numbers in UV:
//   uv.x = glow mask (0 = none, 1 = full bioluminescence)
//   uv.y = body coordinate (0 at head/base/center, 1 at tail/tip/rim; see the modes below)

import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    view_transformations::position_world_to_clip,
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

struct SeaParams {
    // x: mode, y: amplitude, z: angular speed, w: wavenumber along uv.y
    motion: vec4<f32>,
    // x: stiffness near uv.y = 0 (swim), y: arm-angle multiplier (arms) / fall height (snow),
    // z: caustic strength, w: phase offset
    extra: vec4<f32>,
    // rgb: glow color (linear, can exceed 1), a: flicker
    glow: vec4<f32>,
    // Picked-species highlight: rgb rim color (linear), a: strength (0 = off)
    mark: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sea: SeaParams;

const MODE_SWIM: i32 = 1;
const MODE_SWAY: i32 = 2;
const MODE_PULSE: i32 = 3;
const MODE_ARMS: i32 = 4;
const MODE_SNOW: i32 = 5;
const MODE_FLUKE: i32 = 6;

fn displace(p: vec3<f32>, body: f32, origin: vec3<f32>) -> vec3<f32> {
    let mode = i32(sea.motion.x + 0.5);
    let amp = sea.motion.y;
    let speed = sea.motion.z;
    let k = sea.motion.w;
    let t = globals.time;
    // Each instance gets its own phase from where it is, so a school doesn't beat in lockstep.
    let ph = dot(origin, vec3<f32>(0.37, 0.11, 0.53)) + sea.extra.w;
    var q = p;
    if mode == MODE_SWIM {
        // Local +Z is forward; the wave runs head to tail and grows toward the tail.
        let w = mix(sea.extra.x, 1.0, clamp(body, 0.0, 1.3) * clamp(body, 0.0, 1.3));
        let local_ph = dot(p.xz, vec2<f32>(0.9, 0.0)) * 0.7; // fish side by side in a school differ
        q.x += amp * w * sin(k * body - speed * t + ph + local_ph);
    } else if mode == MODE_FLUKE {
        // Whales and dolphins: the same wave, but up and down. The flukes lead the beat.
        let w = mix(sea.extra.x, 1.0, clamp(body, 0.0, 1.3) * clamp(body, 0.0, 1.3));
        q.y += amp * w * sin(k * body - speed * t + ph);
    } else if mode == MODE_SWAY {
        let b = body * body;
        q.x += amp * b * sin(speed * t + ph + k * body);
        q.z += amp * 0.7 * b * cos(speed * 0.77 * t + ph * 1.3 + k * body);
    } else if mode == MODE_PULSE {
        let s = sin(speed * t + ph);
        if body <= 0.5 {
            // bell: squeeze the rim in, lift the dome a little
            let rim = body * 2.0;
            q.x *= 1.0 - amp * s * rim;
            q.z *= 1.0 - amp * s * rim;
            q.y += amp * 0.4 * s * (1.0 - rim);
        } else {
            let tip = (body - 0.5) * 2.0;
            q.x *= 1.0 - amp * s;
            q.z *= 1.0 - amp * s;
            q.x += amp * 1.5 * tip * sin(k * tip - speed * t + ph);
            q.z += amp * 1.5 * tip * cos(k * tip - speed * 0.8 * t + ph);
        }
    } else if mode == MODE_ARMS {
        let ang = atan2(p.z, p.x);
        q.y += amp * body * sin(speed * t + ph + k * body + sea.extra.y * ang);
    } else if mode == MODE_SNOW {
        // uv.y holds the particle's rest height; fall and wrap within extra.y.
        let h = sea.extra.y;
        let y = body - speed * t;
        let wrapped = y - floor(y / h) * h;
        q.y = p.y - body + wrapped;
        q.x += amp * sin(t * 0.3 + body * 3.1);
    }
    return q;
}

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    var vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);
    let origin = world_from_local[3].xyz;
    var body = 0.0;
@if(VERTEX_UVS_A)
    body = vertex.uv.y;
    let moved = displace(vertex.position, body, origin);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(moved, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;
    return out;
}

// Cheap animated caustics: two drifting, warped sine lattices multiplied together.
fn caustic(p: vec2<f32>, t: f32) -> f32 {
    var q = p * 0.35;
    q += vec2<f32>(sin(q.y * 1.7 + t * 0.6), cos(q.x * 1.3 - t * 0.5)) * 0.6;
    let a = abs(sin(q.x + t * 0.4) + sin(q.y * 1.2 - t * 0.3));
    let r = vec2<f32>(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) * 1.4;
    let b = abs(sin(r.x - t * 0.5) + sin(r.y + t * 0.35));
    let c = (1.0 - min(a, 1.0)) * (1.0 - min(b, 1.0));
    return pow(c, 1.5) * 3.0;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    var out: FragmentOutput;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }
    let t = globals.time;
    // Sunlight fades and turns blue with depth (world y = 0 is the surface), so the deep
    // reads as deep and glowing things stand out there.
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        let deep = clamp(-in.world_position.y / 70.0, 0.0, 1.0);
        let tint = mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.6, 0.85), sqrt(deep));
        out.color = vec4<f32>(out.color.rgb * tint, out.color.a);
    }
    // Bioluminescence: glow mask in uv.x, slow breathing flicker.
    let flicker = 1.0 - sea.glow.a * (0.5 + 0.5 * sin(t * 2.3 + in.world_position.x * 1.7 + in.world_position.z));
    var glow_mask = 0.0;
@if(VERTEX_UVS_A)
    glow_mask = in.uv.x;
    out.color = vec4<f32>(out.color.rgb + sea.glow.rgb * glow_mask * flicker, out.color.a);
    // Picked-species highlight: shade toward the highlight color (keeping light and dark), plus
    // a bright rim where the surface turns away from the camera, so the shape stands out
    // whatever its own colors are. The rim breathes with mark.a; the tint holds steady.
    if sea.mark.a > 0.0 {
        let facing = abs(dot(normalize(pbr_input.N), normalize(pbr_input.V)));
        let rim = pow(1.0 - facing, 2.0);
        let tinted = mix(out.color.rgb, sea.mark.rgb * max(dot(out.color.rgb, vec3<f32>(0.3, 0.6, 0.1)), 0.25) * 1.8, 0.7);
        out.color = vec4<f32>(tinted + sea.mark.rgb * sea.mark.a * 1.5 * rim, out.color.a);
    }
    // Caustics fade with depth (world y = 0 is the surface; 1 unit is 60 m).
    if sea.extra.z > 0.0 {
        let depth_fade = exp(in.world_position.y / 9.0);
        let up = clamp(in.world_normal.y, 0.0, 1.0);
        let c = caustic(in.world_position.xz, t) * depth_fade * sea.extra.z * (0.3 + 0.7 * up);
        out.color = vec4<f32>(out.color.rgb + vec3<f32>(0.55, 0.8, 1.0) * c * pbr_input.material.base_color.rgb, out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
