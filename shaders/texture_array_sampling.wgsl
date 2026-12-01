// Isolated Phase 3C shader experiment. Not bound to the live Bevy renderer.
// Every array layer must have identical dimensions, format, and mip structure.
@group(1) @binding(0)
var block_texture_array: texture_2d_array<f32>;
@group(1) @binding(1)
var block_sampler: sampler;

struct ArrayFragmentInput {
    @location(0) tile_uv: vec2<f32>,
    @location(1) texture_layer: i32,
};

@fragment
fn texture_array_fragment(input: ArrayFragmentInput) -> @location(0) vec4<f32> {
    let tile_local_uv = fract(input.tile_uv);
    return textureSample(
        block_texture_array,
        block_sampler,
        tile_local_uv,
        input.texture_layer
    );
}
