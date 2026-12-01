//! Platform-neutral, bounded resource manifest validation.
//!
//! This module intentionally has no Android, filesystem, image-decoder, or Bevy
//! dependency. Callers provide already-bounded manifest bytes and receive
//! validated logical IDs and relative resource paths.

use serde::Deserialize;
use std::collections::HashSet;

pub const RESOURCE_MANIFEST_VERSION: u32 = 1;
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;
pub const MAX_TEXTURES_PER_MANIFEST: usize = 512;
pub const MAX_RESOURCE_ID_BYTES: usize = 128;
pub const MAX_RESOURCE_PATH_BYTES: usize = 240;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId(String);

impl ResourceId {
    pub fn parse(value: &str) -> Result<Self, ManifestError> {
        if value.is_empty() || value.len() > MAX_RESOURCE_ID_BYTES || !value.is_ascii() {
            return Err(ManifestError::InvalidResourceId);
        }

        let Some((namespace, path)) = value.split_once(':') else {
            return Err(ManifestError::InvalidResourceId);
        };
        if namespace.is_empty()
            || namespace == "."
            || namespace == ".."
            || path.is_empty()
            || path.contains(':')
        {
            return Err(ManifestError::InvalidResourceId);
        }

        let valid_namespace = namespace.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || matches!(byte, b'_' | b'-' | b'.')
        });
        let valid_path_chars = path.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || matches!(byte, b'_' | b'-' | b'.' | b'/')
        });
        let valid_segments = path
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..");

        if !valid_namespace || !valid_path_chars || !valid_segments {
            return Err(ManifestError::InvalidResourceId);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureAsset {
    pub id: ResourceId,
    /// Normalized relative path inside the resource pack.
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceManifest {
    pub format_version: u32,
    pub pack_id: ResourceId,
    pub textures: Vec<TextureAsset>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    format_version: u32,
    pack_id: String,
    textures: Vec<RawTextureAsset>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTextureAsset {
    id: String,
    file: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestError {
    EmptyManifest,
    ManifestTooLarge,
    InvalidJson,
    UnsupportedVersion,
    InvalidResourceId,
    InvalidResourcePath,
    TooManyTextures,
    DuplicateTextureId,
    DuplicateTexturePath,
}

impl ResourceManifest {
    /// Parse and validate a project-owned JSON manifest from bounded bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self, ManifestError> {
        if bytes.is_empty() {
            return Err(ManifestError::EmptyManifest);
        }
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(ManifestError::ManifestTooLarge);
        }

        let raw: RawManifest =
            serde_json::from_slice(bytes).map_err(|_| ManifestError::InvalidJson)?;

        if raw.format_version != RESOURCE_MANIFEST_VERSION {
            return Err(ManifestError::UnsupportedVersion);
        }
        if raw.textures.len() > MAX_TEXTURES_PER_MANIFEST {
            return Err(ManifestError::TooManyTextures);
        }

        let pack_id = ResourceId::parse(&raw.pack_id)?;
        let mut ids = HashSet::with_capacity(raw.textures.len());
        let mut paths = HashSet::with_capacity(raw.textures.len());
        let mut textures = Vec::with_capacity(raw.textures.len());

        for raw_texture in raw.textures {
            let id = ResourceId::parse(&raw_texture.id)?;
            if !ids.insert(id.clone()) {
                return Err(ManifestError::DuplicateTextureId);
            }

            validate_resource_path(&raw_texture.file)?;
            if !paths.insert(raw_texture.file.clone()) {
                return Err(ManifestError::DuplicateTexturePath);
            }

            textures.push(TextureAsset {
                id,
                file: raw_texture.file,
            });
        }

        Ok(Self {
            format_version: raw.format_version,
            pack_id,
            textures,
        })
    }
}

/// Validate a ZIP-style relative path without touching the filesystem.
///
/// Backslashes, absolute paths, drive prefixes, empty segments, and traversal
/// segments are rejected so the same rules apply on every host platform.
pub fn validate_resource_path(path: &str) -> Result<(), ManifestError> {
    if path.is_empty()
        || path.len() > MAX_RESOURCE_PATH_BYTES
        || !path.is_ascii()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.bytes().any(|byte| byte == 0 || byte.is_ascii_control())
    {
        return Err(ManifestError::InvalidResourcePath);
    }

    let valid_segments = path
        .split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..");
    if !valid_segments {
        return Err(ManifestError::InvalidResourcePath);
    }

    let valid_chars = path.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'/')
    });
    if !valid_chars {
        return Err(ManifestError::InvalidResourcePath);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &[u8] = br#"{
        "format_version": 1,
        "pack_id": "rustcraft:base",
        "textures": [
            {"id": "rustcraft:block/grass_top", "file": "textures/grass_top.png"},
            {"id": "rustcraft:block/stone", "file": "textures/stone.png"}
        ]
    }"#;

    #[test]
    fn parses_valid_manifest_and_preserves_logical_ids() {
        let manifest = ResourceManifest::parse(VALID).expect("valid manifest");
        assert_eq!(manifest.pack_id.as_str(), "rustcraft:base");
        assert_eq!(manifest.textures.len(), 2);
        assert_eq!(
            manifest.textures[0].id.as_str(),
            "rustcraft:block/grass_top"
        );
        assert_eq!(manifest.textures[0].file, "textures/grass_top.png");
    }

    #[test]
    fn rejects_empty_and_oversized_manifests() {
        assert_eq!(
            ResourceManifest::parse(b""),
            Err(ManifestError::EmptyManifest)
        );
        let oversized = vec![b' '; MAX_MANIFEST_BYTES + 1];
        assert_eq!(
            ResourceManifest::parse(&oversized),
            Err(ManifestError::ManifestTooLarge)
        );
    }

    #[test]
    fn rejects_malformed_json_and_unknown_required_schema_version() {
        assert_eq!(
            ResourceManifest::parse(b"{not-json"),
            Err(ManifestError::InvalidJson)
        );
        let unsupported = br#"{"format_version":2,"pack_id":"rustcraft:base","textures":[]}"#;
        assert_eq!(
            ResourceManifest::parse(unsupported),
            Err(ManifestError::UnsupportedVersion)
        );
    }

    #[test]
    fn rejects_unknown_manifest_fields() {
        let bytes = br#"{"format_version":1,"pack_id":"rustcraft:base","textures":[],"script":"run"}"#;
        assert_eq!(
            ResourceManifest::parse(bytes),
            Err(ManifestError::InvalidJson)
        );
    }

    #[test]
    fn rejects_invalid_and_traversal_resource_ids() {
        for id in [
            "missing-namespace",
            "RustCraft:block/stone",
            "rustcraft:../secret",
            "rustcraft:block//stone",
            "rustcraft:",
            ".:block/stone",
            "..:block/stone",
            "rustcraft:block:stone",
        ] {
            assert_eq!(ResourceId::parse(id), Err(ManifestError::InvalidResourceId));
        }
    }

    #[test]
    fn rejects_absolute_and_traversal_resource_paths() {
        for path in [
            "",
            "/textures/stone.png",
            "../secret.png",
            "textures/../secret.png",
            "textures//stone.png",
            "C:/secret.png",
            "textures\\stone.png",
            "textures/stone image.png",
        ] {
            assert_eq!(
                validate_resource_path(path),
                Err(ManifestError::InvalidResourcePath),
                "path should be rejected: {path}"
            );
        }
    }

    #[test]
    fn accepts_normalized_relative_resource_paths() {
        assert_eq!(
            validate_resource_path("textures/blocks/stone_01.png"),
            Ok(())
        );
    }

    #[test]
    fn rejects_duplicate_texture_ids_and_paths() {
        let duplicate_id = br#"{
            "format_version":1,
            "pack_id":"rustcraft:base",
            "textures":[
                {"id":"rustcraft:block/stone","file":"textures/stone.png"},
                {"id":"rustcraft:block/stone","file":"textures/stone_alt.png"}
            ]
        }"#;
        assert_eq!(
            ResourceManifest::parse(duplicate_id),
            Err(ManifestError::DuplicateTextureId)
        );

        let duplicate_path = br#"{
            "format_version":1,
            "pack_id":"rustcraft:base",
            "textures":[
                {"id":"rustcraft:block/stone","file":"textures/stone.png"},
                {"id":"rustcraft:block/stone_alt","file":"textures/stone.png"}
            ]
        }"#;
        assert_eq!(
            ResourceManifest::parse(duplicate_path),
            Err(ManifestError::DuplicateTexturePath)
        );
    }

    #[test]
    fn rejects_more_than_the_texture_limit() {
        let textures = (0..=MAX_TEXTURES_PER_MANIFEST)
            .map(|index| format!(
                r#"{{"id":"rustcraft:block/texture_{index}","file":"textures/texture_{index}.png"}}"#
            ))
            .collect::<Vec<_>>()
            .join(",");
        let json = format!(
            r#"{{"format_version":1,"pack_id":"rustcraft:base","textures":[{textures}]}}"#
        );
        assert_eq!(
            ResourceManifest::parse(json.as_bytes()),
            Err(ManifestError::TooManyTextures)
        );
    }
}
