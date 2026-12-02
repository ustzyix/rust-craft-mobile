#import bevy_pbr::forward_io::VertexOutput

@group(2) @binding(0) var<uniform> atlas_rect: vec4<f32>;
@group(2) @binding(1) var atlas_texture: texture_2d<f32>;
@group(2) @binding(2) var atlas_sampler: sampler;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let tile_uv = fract(mesh.uv);
    let atlas_uv = atlas_rect.xy + tile_uv * atlas_rect.zw;
    return textureSample(atlas_texture, atlas_sampler, atlas_uv);
}
