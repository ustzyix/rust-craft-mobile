#import bevy_pbr::forward_io::VertexOutput

@group(2) @binding(0) var array_texture: texture_2d_array<f32>;
@group(2) @binding(1) var array_sampler: sampler;
@group(2) @binding(2) var<uniform> array_layer: u32;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let tile_uv = fract(mesh.uv);
    return textureSample(array_texture, array_sampler, tile_uv, i32(array_layer));
}
