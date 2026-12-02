//! Deterministic CPU atlas packing over bounded, already-decoded PNG textures.
//!
//! PNG decoding and ZIP resource-pack validation are centralized in
//! resource_image.rs / resource_archive.rs. This module owns atlas layout only.

use std::num::NonZeroU32;

use crate::resource_image::{DecodedTexture, MAX_IMAGE_DIMENSION};
use crate::resources::ResourceId;

pub const MAX_ATLAS_TEXTURES: usize = 512;
pub const MAX_ATLAS_WIDTH: u32 = 1024;
pub const MAX_ATLAS_HEIGHT: u32 = 2048;
pub const ATLAS_GUTTER: u32 = 2;
pub const MAX_ATLAS_BYTES: usize = (MAX_ATLAS_WIDTH * MAX_ATLAS_HEIGHT * 4) as usize;
pub const MAX_ATLAS_INPUT_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasRegion {
    /// Interior texture rectangle; gutter pixels are outside this rectangle.
    pub x: u32,
    pub y: u32,
    pub width: NonZeroU32,
    pub height: NonZeroU32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasEntry {
    pub id: ResourceId,
    pub region: AtlasRegion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuTextureAtlas {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
    /// Sorted by ResourceId for deterministic lookup and serialization.
    pub entries: Vec<AtlasEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtlasBuildError {
    TooManyTextures,
    DuplicateTextureId,
    InvalidPixelBuffer,
    DecodedTexturesTooLarge,
    ImageDimensionsExceeded,
    TextureTooLarge,
    AtlasCapacityExceeded,
    AllocationOverflow,
}

impl CpuTextureAtlas {
    /// Build a deterministic shelf-packed atlas. Inputs are sorted by logical ID;
    /// each tile receives a two-pixel edge-extruded gutter for filtered sampling.
    pub fn build(textures: &[DecodedTexture]) -> Result<Self, AtlasBuildError> {
        if textures.len() > MAX_ATLAS_TEXTURES {
            return Err(AtlasBuildError::TooManyTextures);
        }

        let mut ordered: Vec<&DecodedTexture> = textures.iter().collect();
        ordered.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));

        for pair in ordered.windows(2) {
            if pair[0].id == pair[1].id {
                return Err(AtlasBuildError::DuplicateTextureId);
            }
        }

        // Validate all source buffers and the aggregate memory budget before
        // calculating placements or allocating the atlas pixel buffer.
        let mut total_decoded_bytes = 0_u64;
        for texture in &ordered {
            let expected = u64::from(texture.width)
                .checked_mul(u64::from(texture.height))
                .and_then(|pixels| pixels.checked_mul(4))
                .ok_or(AtlasBuildError::AllocationOverflow)?;
            if texture.width == 0 || texture.height == 0 || texture.rgba8.len() as u64 != expected {
                return Err(AtlasBuildError::InvalidPixelBuffer);
            }
            if texture.width > MAX_IMAGE_DIMENSION || texture.height > MAX_IMAGE_DIMENSION {
                return Err(AtlasBuildError::ImageDimensionsExceeded);
            }
            total_decoded_bytes = total_decoded_bytes.checked_add(expected)
                .ok_or(AtlasBuildError::AllocationOverflow)?;
            if total_decoded_bytes > MAX_ATLAS_INPUT_BYTES {
                return Err(AtlasBuildError::DecodedTexturesTooLarge);
            }
        }

        let mut placements = Vec::with_capacity(ordered.len());
        let mut cursor_x = 0_u32;
        let mut cursor_y = 0_u32;
        let mut row_height = 0_u32;

        for texture in &ordered {
            let padded_width = texture.width.checked_add(ATLAS_GUTTER * 2)
                .ok_or(AtlasBuildError::AllocationOverflow)?;
            let padded_height = texture.height.checked_add(ATLAS_GUTTER * 2)
                .ok_or(AtlasBuildError::AllocationOverflow)?;
            if padded_width > MAX_ATLAS_WIDTH || padded_height > MAX_ATLAS_HEIGHT {
                return Err(AtlasBuildError::TextureTooLarge);
            }

            if cursor_x + padded_width > MAX_ATLAS_WIDTH {
                cursor_x = 0;
                cursor_y = cursor_y.checked_add(row_height)
                    .ok_or(AtlasBuildError::AllocationOverflow)?;
                row_height = 0;
            }
            if cursor_y + padded_height > MAX_ATLAS_HEIGHT {
                return Err(AtlasBuildError::AtlasCapacityExceeded);
            }

            placements.push((texture, cursor_x + ATLAS_GUTTER, cursor_y + ATLAS_GUTTER));
            cursor_x += padded_width;
            row_height = row_height.max(padded_height);
        }

        let used_height = if placements.is_empty() {
            1
        } else {
            cursor_y.checked_add(row_height)
                .ok_or(AtlasBuildError::AllocationOverflow)?
        };
        let atlas_height = used_height.next_power_of_two().min(MAX_ATLAS_HEIGHT);
        let atlas_len = usize::try_from(
            u64::from(MAX_ATLAS_WIDTH) * u64::from(atlas_height) * 4
        ).map_err(|_| AtlasBuildError::AllocationOverflow)?;
        if atlas_len > MAX_ATLAS_BYTES {
            return Err(AtlasBuildError::AllocationOverflow);
        }
        let mut rgba8 = vec![0_u8; atlas_len];
        let mut entries = Vec::with_capacity(placements.len());

        for (texture, x, y) in placements {
            blit_with_extruded_gutter(&mut rgba8, MAX_ATLAS_WIDTH, texture, x, y);
            entries.push(AtlasEntry {
                id: texture.id.clone(),
                region: AtlasRegion {
                    x,
                    y,
                    width: NonZeroU32::new(texture.width).expect("validated non-zero width"),
                    height: NonZeroU32::new(texture.height).expect("validated non-zero height"),
                },
            });
        }

        Ok(Self { width: MAX_ATLAS_WIDTH, height: atlas_height, rgba8, entries })
    }

    pub fn region(&self, id: &ResourceId) -> Option<AtlasRegion> {
        self.entries
            .binary_search_by(|entry| entry.id.as_str().cmp(id.as_str()))
            .ok()
            .map(|index| self.entries[index].region)
    }

    /// CPU reference for fragment-stage tile UV mapping, after interpolation.
    /// Applying this to mesh vertices would collapse whole-tile UV ranges.
    /// Negative and positive integer coordinates repeat identically.
    pub fn map_fragment_tile_uv(&self, region: AtlasRegion, tile_uv: [f32; 2]) -> Option<[f32; 2]> {
        if !tile_uv[0].is_finite() || !tile_uv[1].is_finite() || self.width == 0 || self.height == 0 {
            return None;
        }
        let region_right = region.x.checked_add(region.width.get())?;
        let region_bottom = region.y.checked_add(region.height.get())?;
        if region_right > self.width || region_bottom > self.height {
            return None;
        }
        let u = tile_uv[0].rem_euclid(1.0);
        let v = tile_uv[1].rem_euclid(1.0);
        let pixel_x = region.x as f32 + 0.5 + u * (region.width.get() as f32 - 1.0);
        let pixel_y = region.y as f32 + 0.5 + v * (region.height.get() as f32 - 1.0);
        Some([pixel_x / self.width as f32, pixel_y / self.height as f32])
    }
}

fn blit_with_extruded_gutter(
    atlas: &mut [u8],
    atlas_width: u32,
    texture: &DecodedTexture,
    x: u32,
    y: u32,
) {
    let min_x = x - ATLAS_GUTTER;
    let min_y = y - ATLAS_GUTTER;
    let padded_width = texture.width + ATLAS_GUTTER * 2;
    let padded_height = texture.height + ATLAS_GUTTER * 2;

    for py in 0..padded_height {
        for px in 0..padded_width {
            let source_x = (px as i64 - i64::from(ATLAS_GUTTER))
                .clamp(0, i64::from(texture.width - 1)) as u32;
            let source_y = (py as i64 - i64::from(ATLAS_GUTTER))
                .clamp(0, i64::from(texture.height - 1)) as u32;
            let source = ((source_y * texture.width + source_x) * 4) as usize;
            let target_x = min_x + px;
            let target_y = min_y + py;
            let target = ((target_y * atlas_width + target_x) * 4) as usize;
            atlas[target..target + 4].copy_from_slice(&texture.rgba8[source..source + 4]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn resource_id(value: &str) -> ResourceId {
        ResourceId::parse(value).expect("test resource id")
    }

    fn decoded(id: &str, width: u32, height: u32, color: [u8; 4]) -> DecodedTexture {
        DecodedTexture {
            id: resource_id(id),
            file: format!("{id}.png"),
            width,
            height,
            rgba8: color.repeat((width * height) as usize),
        }
    }

    #[test]
    fn atlas_is_deterministic_and_entries_are_sorted() {
        let a = decoded("rustcraft:block/z", 2, 2, [0, 0, 255, 255]);
        let b = decoded("rustcraft:block/a", 2, 2, [255, 0, 0, 255]);
        let first = CpuTextureAtlas::build(&[a.clone(), b.clone()]).unwrap();
        let second = CpuTextureAtlas::build(&[b, a]).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.entries[0].id.as_str(), "rustcraft:block/a");
    }

    #[test]
    fn gutter_extrudes_edge_pixels_and_uvs_stay_inside_tile_centers() {
        let atlas = CpuTextureAtlas::build(&[decoded("rustcraft:block/stone", 2, 2, [7, 8, 9, 255])]).unwrap();
        let region = atlas.region(&resource_id("rustcraft:block/stone")).unwrap();
        let gutter_pixel = ((region.y - 1) * atlas.width + region.x - 1) as usize * 4;
        assert_eq!(&atlas.rgba8[gutter_pixel..gutter_pixel + 4], &[7, 8, 9, 255]);

        let uv0 = atlas.map_fragment_tile_uv(region, [0.0, 0.0]).unwrap();
        let uv1 = atlas.map_fragment_tile_uv(region, [1.0, 1.0]).unwrap();
        let uv_negative = atlas.map_fragment_tile_uv(region, [-1.0, -1.0]).unwrap();
        let uv_quarter = atlas.map_fragment_tile_uv(region, [0.25, 0.75]).unwrap();
        let uv_repeated = atlas.map_fragment_tile_uv(region, [2.25, -1.25]).unwrap();
        assert_eq!(uv0, uv1);
        assert_eq!(uv0, uv_negative);
        assert_eq!(uv_quarter, uv_repeated);
        assert!(uv0[0] > region.x as f32 / atlas.width as f32);
        assert!(uv0[1] > region.y as f32 / atlas.height as f32);
        assert!(atlas.map_fragment_tile_uv(region, [f32::NAN, 0.0]).is_none());
        let outside = AtlasRegion {
            x: atlas.width,
            y: 0,
            width: NonZeroU32::new(1).unwrap(),
            height: NonZeroU32::new(1).unwrap(),
        };
        assert!(atlas.map_fragment_tile_uv(outside, [0.5, 0.5]).is_none());
    }

    #[test]
    fn rejects_total_decoded_texture_memory_over_limit() {
        let textures = (0..17)
            .map(|index| decoded(&format!("rustcraft:block/large_{index}"), 512, 512, [1, 2, 3, 4]))
            .collect::<Vec<_>>();
        assert_eq!(CpuTextureAtlas::build(&textures), Err(AtlasBuildError::DecodedTexturesTooLarge));
    }

    #[test]
    fn rejects_forged_texture_dimensions_at_atlas_boundary() {
        let too_wide = DecodedTexture {
            id: resource_id("rustcraft:block/too_wide"),
            file: "too_wide.png".to_owned(),
            width: MAX_IMAGE_DIMENSION + 1,
            height: 1,
            rgba8: vec![0; ((MAX_IMAGE_DIMENSION + 1) * 4) as usize],
        };
        assert_eq!(
            CpuTextureAtlas::build(&[too_wide]),
            Err(AtlasBuildError::ImageDimensionsExceeded)
        );

        let too_large = DecodedTexture {
            id: resource_id("rustcraft:block/too_large"),
            file: "too_large.png".to_owned(),
            width: 512,
            height: 513,
            rgba8: vec![0; 512 * 513 * 4],
        };
        assert_eq!(
            CpuTextureAtlas::build(&[too_large]),
            Err(AtlasBuildError::ImageDimensionsExceeded)
        );
    }

    #[test]
    fn rejects_duplicate_ids_and_malformed_pixel_buffers() {
        let a = decoded("rustcraft:block/stone", 1, 1, [1, 2, 3, 4]);
        assert_eq!(CpuTextureAtlas::build(&[a.clone(), a.clone()]), Err(AtlasBuildError::DuplicateTextureId));
        let malformed = DecodedTexture { rgba8: vec![1, 2, 3], ..a };
        assert_eq!(CpuTextureAtlas::build(&[malformed]), Err(AtlasBuildError::InvalidPixelBuffer));
    }
}
