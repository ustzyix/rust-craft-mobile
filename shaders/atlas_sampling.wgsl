// Isolated Phase 3C shader experiment. Not bound to the live Bevy renderer.
// atlas_rect_px stores normalized coordinates at the centers of the first and
// last texels inside one tile; gutters remain outside that rectangle.
@group(1) @binding(0)
var atlas_texture: texture_2d<f32>;
@group(1) @binding(1)
var atlas_sampler: sampler;

struct AtlasFragmentInput {
    @location(0) tile_uv: vec2<f32>,
    @location(1) atlas_rect_px: vec4<f32>,
};

@fragment
fn atlas_fragment(input: AtlasFragmentInput) -> @location(0) vec4<f32> {
    let tile_local_uv = fract(input.tile_uv);
    let atlas_uv = mix(input.atlas_rect_px.xy, input.atlas_rect_px.zw, tile_local_uv);
    return textureSample(atlas_texture, atlas_sampler, atlas_uv);
}
