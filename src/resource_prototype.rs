//! CPU-only image decode and deterministic atlas prototype.
//!
//! This module deliberately does not create Bevy assets or touch Android storage.
//! It accepts caller-owned bounded PNG bytes and produces a CPU atlas suitable
//! for evaluating texture-array versus atlas sampling on the target device.

use std::{io::Cursor, num::NonZeroU32};

use image::{ImageFormat, ImageReader, Limits};

use crate::resources::ResourceId;

pub const MAX_PNG_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_IMAGE_DIMENSION: u32 = 512;
pub const MAX_DECODED_IMAGE_BYTES: u64 = 1024 * 1024;
pub const MAX_TOTAL_DECODED_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_ATLAS_TEXTURES: usize = 512;
pub const MAX_ATLAS_WIDTH: u32 = 1024;
pub const MAX_ATLAS_HEIGHT: u32 = 2048;
pub const ATLAS_GUTTER: u32 = 2;
pub const MAX_ATLAS_BYTES: usize = (MAX_ATLAS_WIDTH * MAX_ATLAS_HEIGHT * 4) as usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTexture {
    pub id: ResourceId,
    pub width: u32,
    pub height: u32,
    /// Row-major, tightly packed RGBA8 pixels.
    pub rgba8: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageDecodeError {
    EmptyInput,
    InputTooLarge,
    UnsupportedFormat,
    InvalidImage,
    InvalidDimensions,
    DecodedImageTooLarge,
}

pub fn decode_png(id: ResourceId, bytes: &[u8]) -> Result<DecodedTexture, ImageDecodeError> {
    if bytes.is_empty() {
        return Err(ImageDecodeError::EmptyInput);
    }
    if bytes.len() > MAX_PNG_BYTES {
        return Err(ImageDecodeError::InputTooLarge);
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ImageDecodeError::UnsupportedFormat);
    }
    // PNG stores dimensions in the fixed IHDR chunk. Reject oversized images
    // before invoking a decoder or allowing it to allocate pixel buffers.
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return Err(ImageDecodeError::InvalidImage);
    }
    let header_width = u32::from_be_bytes(bytes[16..20].try_into().expect("four-byte PNG width"));
    let header_height = u32::from_be_bytes(bytes[20..24].try_into().expect("four-byte PNG height"));
    if header_width == 0 || header_height == 0
        || header_width > MAX_IMAGE_DIMENSION || header_height > MAX_IMAGE_DIMENSION
    {
        return Err(ImageDecodeError::InvalidDimensions);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODED_IMAGE_BYTES);

    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|_| ImageDecodeError::InvalidImage)?;
    let width = decoded.width();
    let height = decoded.height();
    if width == 0 || height == 0 || width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err(ImageDecodeError::InvalidDimensions);
    }

    let expected_len = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(ImageDecodeError::DecodedImageTooLarge)?;
    if expected_len > MAX_DECODED_IMAGE_BYTES {
        return Err(ImageDecodeError::DecodedImageTooLarge);
    }

    let rgba8 = decoded.into_rgba8().into_raw();
    if rgba8.len() as u64 != expected_len {
        return Err(ImageDecodeError::InvalidImage);
    }

    Ok(DecodedTexture { id, width, height, rgba8 })
}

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
    DecodedImageTooLarge,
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
            if expected > MAX_DECODED_IMAGE_BYTES {
                return Err(AtlasBuildError::DecodedImageTooLarge);
            }
            total_decoded_bytes = total_decoded_bytes.checked_add(expected)
                .ok_or(AtlasBuildError::AllocationOverflow)?;
            if total_decoded_bytes > MAX_TOTAL_DECODED_BYTES {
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
    use image::{ImageEncoder, Rgba, RgbaImage};

    fn resource_id(value: &str) -> ResourceId {
        ResourceId::parse(value).expect("test resource id")
    }

    fn png_bytes(width: u32, height: u32, pixel: [u8; 4]) -> Vec<u8> {
        let image = RgbaImage::from_pixel(width, height, Rgba(pixel));
        let mut bytes = Cursor::new(Vec::new());
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(image.as_raw(), width, height, image::ExtendedColorType::Rgba8)
            .expect("encode test PNG");
        bytes.into_inner()
    }

    fn decoded(id: &str, width: u32, height: u32, color: [u8; 4]) -> DecodedTexture {
        decode_png(resource_id(id), &png_bytes(width, height, color)).expect("decode test PNG")
    }

    #[test]
    fn decodes_bounded_png_to_tightly_packed_rgba8() {
        let texture = decoded("rustcraft:block/stone", 2, 3, [12, 34, 56, 255]);
        assert_eq!((texture.width, texture.height), (2, 3));
        assert_eq!(texture.rgba8.len(), 2 * 3 * 4);
        assert_eq!(&texture.rgba8[..4], &[12, 34, 56, 255]);
    }

    #[test]
    fn rejects_empty_oversized_and_non_png_input() {
        assert_eq!(decode_png(resource_id("rustcraft:block/a"), &[]), Err(ImageDecodeError::EmptyInput));
        assert_eq!(decode_png(resource_id("rustcraft:block/a"), &vec![0_u8; MAX_PNG_BYTES + 1]), Err(ImageDecodeError::InputTooLarge));
        assert_eq!(decode_png(resource_id("rustcraft:block/a"), b"not a png"), Err(ImageDecodeError::UnsupportedFormat));
    }

    #[test]
    fn rejects_oversized_dimensions_from_png_header_before_decode() {
        let bytes = png_bytes(MAX_IMAGE_DIMENSION + 1, 1, [1, 2, 3, 4]);
        assert_eq!(
            decode_png(resource_id("rustcraft:block/oversized"), &bytes),
            Err(ImageDecodeError::InvalidDimensions)
        );
    }

    #[test]
    fn rejects_corrupt_png_data() {
        let mut bytes = png_bytes(1, 1, [1, 2, 3, 4]);
        bytes.truncate(bytes.len() / 2);
        assert_eq!(decode_png(resource_id("rustcraft:block/a"), &bytes), Err(ImageDecodeError::InvalidImage));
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
        let uv1 = atlas.map_repeating_uv(region, [1.0, 1.0]).unwrap();
        let uv_negative = atlas.map_repeating_uv(region, [-1.0, -1.0]).unwrap();
        let uv_quarter = atlas.map_repeating_uv(region, [0.25, 0.75]).unwrap();
        let uv_repeated = atlas.map_repeating_uv(region, [2.25, -1.25]).unwrap();
        assert_eq!(uv0, uv1);
        assert_eq!(uv0, uv_negative);
        assert_eq!(uv_quarter, uv_repeated);
        assert!(uv0[0] > region.x as f32 / atlas.width as f32);
        assert!(uv0[1] > region.y as f32 / atlas.height as f32);
        assert!(atlas.map_repeating_uv(region, [f32::NAN, 0.0]).is_none());
        let outside = AtlasRegion {
            x: atlas.width,
            y: 0,
            width: NonZeroU32::new(1).unwrap(),
            height: NonZeroU32::new(1).unwrap(),
        };
        assert!(atlas.map_repeating_uv(outside, [0.5, 0.5]).is_none());
    }

    #[test]
    fn rejects_total_decoded_texture_memory_over_limit() {
        let textures = (0..17)
            .map(|index| decoded(&format!("rustcraft:block/large_{index}"), 512, 512, [1, 2, 3, 4]))
            .collect::<Vec<_>>();
        assert_eq!(CpuTextureAtlas::build(&textures), Err(AtlasBuildError::DecodedTexturesTooLarge));
    }

    #[test]
    fn rejects_forged_texture_dimensions_and_per_image_memory_over_limit() {
        let too_wide = DecodedTexture {
            id: resource_id("rustcraft:block/too_wide"),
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
