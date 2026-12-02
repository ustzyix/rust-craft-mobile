//! Bounded PNG decoding for validated, user-selected resource packs.
//!
//! This module is platform-neutral: it does not access Android storage, create
//! Bevy assets, or activate resources. Callers provide an in-memory ZIP archive.

use std::io::{Cursor, Read};

use image::{ImageFormat, ImageReader, Limits};
use zip::ZipArchive;

use crate::resource_archive::{validate_resource_pack, ArchiveError};
use crate::resources::ResourceId;

pub const MAX_PNG_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_IMAGE_DIMENSION: u32 = 512;
pub const MAX_DECODED_IMAGE_BYTES: u64 = 1024 * 1024;
pub const MAX_TOTAL_DECODED_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_DECODED_TEXTURES: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTexture {
    pub id: ResourceId,
    pub file: String,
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
    TooManyTextures,
    TotalDecodedDataTooLarge,
    InvalidArchive,
    InvalidManifest,
    MissingTexture,
}

impl From<ArchiveError> for ImageDecodeError {
    fn from(error: ArchiveError) -> Self {
        match error {
            ArchiveError::InvalidManifest => Self::InvalidManifest,
            ArchiveError::MissingManifestResource | ArchiveError::ManifestResourceIsDirectory => Self::MissingTexture,
            _ => Self::InvalidArchive,
        }
    }
}

/// Decode one PNG after checking its signature and IHDR dimensions before
/// invoking the decoder. Decoder allocation is independently capped.
pub fn decode_png(id: ResourceId, file: &str, bytes: &[u8]) -> Result<DecodedTexture, ImageDecodeError> {
    if bytes.is_empty() {
        return Err(ImageDecodeError::EmptyInput);
    }
    if bytes.len() > MAX_PNG_BYTES {
        return Err(ImageDecodeError::InputTooLarge);
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ImageDecodeError::UnsupportedFormat);
    }
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return Err(ImageDecodeError::InvalidImage);
    }

    let header_width = u32::from_be_bytes(bytes[16..20].try_into().map_err(|_| ImageDecodeError::InvalidImage)?);
    let header_height = u32::from_be_bytes(bytes[20..24].try_into().map_err(|_| ImageDecodeError::InvalidImage)?);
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

    Ok(DecodedTexture { id, file: file.to_owned(), width, height, rgba8 })
}

/// Validate ZIP + manifest, then decode every referenced PNG while enforcing
/// per-image and aggregate decoded-memory limits. No files are extracted.
pub fn decode_resource_pack_pngs(bytes: &[u8]) -> Result<Vec<DecodedTexture>, ImageDecodeError> {
    let validated = validate_resource_pack(bytes)?;
    if validated.manifest.textures.len() > MAX_DECODED_TEXTURES {
        return Err(ImageDecodeError::TooManyTextures);
    }

    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| ImageDecodeError::InvalidArchive)?;
    let mut decoded_textures = Vec::with_capacity(validated.manifest.textures.len());
    let mut total_decoded = 0_u64;

    for texture in &validated.manifest.textures {
        let mut entry = archive.by_name(&texture.file)
            .map_err(|_| ImageDecodeError::MissingTexture)?;
        if entry.is_dir() || entry.size() > MAX_PNG_BYTES as u64 {
            return Err(ImageDecodeError::InputTooLarge);
        }

        let mut png_bytes = Vec::with_capacity(entry.size() as usize);
        entry.by_ref().take((MAX_PNG_BYTES + 1) as u64)
            .read_to_end(&mut png_bytes)
            .map_err(|_| ImageDecodeError::InvalidImage)?;
        if png_bytes.len() > MAX_PNG_BYTES {
            return Err(ImageDecodeError::InputTooLarge);
        }

        let decoded = decode_png(texture.id.clone(), &texture.file, &png_bytes)?;
        let decoded_len = decoded.rgba8.len() as u64;
        total_decoded = total_decoded.checked_add(decoded_len)
            .ok_or(ImageDecodeError::TotalDecodedDataTooLarge)?;
        if total_decoded > MAX_TOTAL_DECODED_BYTES {
            return Err(ImageDecodeError::TotalDecodedDataTooLarge);
        }
        decoded_textures.push(decoded);
    }

    Ok(decoded_textures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use image::{ImageEncoder, Rgba, RgbaImage};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn resource_id(value: &str) -> ResourceId {
        ResourceId::parse(value).expect("valid test resource ID")
    }

    fn png_bytes(width: u32, height: u32, pixel: [u8; 4]) -> Vec<u8> {
        let image = RgbaImage::from_pixel(width, height, Rgba(pixel));
        let mut bytes = Cursor::new(Vec::new());
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(image.as_raw(), width, height, image::ExtendedColorType::Rgba8)
            .expect("encode test PNG");
        bytes.into_inner()
    }

    fn make_pack(textures: &[(&str, &str, &[u8])]) -> Vec<u8> {
        let manifest_textures = textures.iter().map(|(id, file, _)| {
            format!(r#"{{"id":"{id}","file":"{file}"}}"#)
        }).collect::<Vec<_>>().join(",");
        let manifest = format!(
            r#"{{"format_version":1,"pack_id":"rustcraft:test","textures":[{manifest_textures}]}}"#
        );
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.start_file("manifest.json", SimpleFileOptions::default()).unwrap();
        writer.write_all(manifest.as_bytes()).unwrap();
        for (_, file, bytes) in textures {
            writer.start_file(*file, SimpleFileOptions::default()).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn decodes_small_png_to_rgba8() {
        let bytes = png_bytes(2, 3, [12, 34, 56, 255]);
        let decoded = decode_png(resource_id("rustcraft:block/stone"), "textures/stone.png", &bytes).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 3));
        assert_eq!(decoded.rgba8.len(), 24);
        assert_eq!(&decoded.rgba8[..4], &[12, 34, 56, 255]);
    }

    #[test]
    fn rejects_empty_oversized_non_png_and_truncated_input() {
        let id = resource_id("rustcraft:block/test");
        assert_eq!(decode_png(id.clone(), "x.png", &[]), Err(ImageDecodeError::EmptyInput));
        assert_eq!(decode_png(id.clone(), "x.png", &vec![0; MAX_PNG_BYTES + 1]), Err(ImageDecodeError::InputTooLarge));
        assert_eq!(decode_png(id.clone(), "x.png", b"not png"), Err(ImageDecodeError::UnsupportedFormat));
        let mut truncated = png_bytes(1, 1, [1, 2, 3, 4]);
        truncated.truncate(truncated.len() / 2);
        assert_eq!(decode_png(id, "x.png", &truncated), Err(ImageDecodeError::InvalidImage));
    }

    #[test]
    fn rejects_oversized_ihdr_dimensions_before_decode() {
        let bytes = png_bytes(MAX_IMAGE_DIMENSION + 1, 1, [1, 2, 3, 4]);
        assert_eq!(
            decode_png(resource_id("rustcraft:block/large"), "large.png", &bytes),
            Err(ImageDecodeError::InvalidDimensions)
        );
    }

    #[test]
    fn decodes_manifest_referenced_images_from_archive() {
        let png = png_bytes(2, 2, [5, 6, 7, 255]);
        let pack = make_pack(&[("rustcraft:block/stone", "textures/stone.png", &png)]);
        let decoded = decode_resource_pack_pngs(&pack).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].file, "textures/stone.png");
        assert_eq!(decoded[0].rgba8.len(), 16);
    }

    #[test]
    fn rejects_invalid_png_referenced_by_manifest() {
        let pack = make_pack(&[("rustcraft:block/stone", "textures/stone.png", b"not png")]);
        assert_eq!(decode_resource_pack_pngs(&pack), Err(ImageDecodeError::UnsupportedFormat));
    }

    #[test]
    fn enforces_aggregate_decoded_memory_limit() {
        let png = png_bytes(512, 512, [1, 2, 3, 255]);
        let files = (0..17).map(|index| {
            (format!("rustcraft:block/t{index}"), format!("textures/t{index}.png"), png.as_slice())
        }).collect::<Vec<_>>();
        let refs = files.iter().map(|(id, file, data)| (id.as_str(), file.as_str(), *data)).collect::<Vec<_>>();
        let pack = make_pack(&refs);
        assert_eq!(decode_resource_pack_pngs(&pack), Err(ImageDecodeError::TotalDecodedDataTooLarge));
    }
}
