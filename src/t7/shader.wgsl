@group(0) @binding(0) var<uniform> u_view_proj: mat4x4<f32>;
@group(1) @binding(0) var<uniform> u_model: mat4x4<f32>;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
}

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) normal: vec3<f32>,
) -> VsOut {
    var out: VsOut;
    out.clip = u_view_proj * u_model * vec4<f32>(position, 1.0);
    // 노멀은 물체 회전만 따라간다 — w=0 이라 이동(translation)은 안 받는다
    out.normal = normalize((u_model * vec4<f32>(normal, 0.0)).xyz);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(normalize(in.normal) * 0.5 + 0.5, 1.0);
}
