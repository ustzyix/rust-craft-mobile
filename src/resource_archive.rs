//! Platform-neutral, bounded ZIP archive inspection for user-selected packs.
//!
//! This module validates archive structure and streams every file entry through
//! bounded counters. It never extracts files or accesses the filesystem.

use std::collections::HashSet;
use std::io::{Cursor, Read};
use zip::ZipArchive;
use crate::resources::{validate_resource_path, ResourceManifest};

pub const MAX_COMPRESSED_ARCHIVE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_ARCHIVE_ENTRIES: usize = 2_048;
pub const MAX_UNCOMPRESSED_ENTRY_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_TOTAL_UNCOMPRESSED_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedArchiveEntry {
    pub path: String,
    pub uncompressed_bytes: u64,
    pub compressed_bytes: u64,
    pub is_directory: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedArchive {
    pub entries: Vec<ValidatedArchiveEntry>,
    pub total_uncompressed_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedResourcePack {
    pub archive: ValidatedArchive,
    pub manifest: ResourceManifest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveError {
    EmptyArchive,
    ArchiveTooLarge,
    InvalidArchive,
    TooManyEntries,
    InvalidEntryPath,
    DuplicateEntryPath,
    EntryTooLarge,
    TotalUncompressedTooLarge,
    EntrySizeMismatch,
    UnsupportedEntry,
    MissingManifest,
    InvalidManifest,
    MissingManifestResource,
    ManifestResourceIsDirectory,
    ManifestIsDirectory,
}

fn normalized_entry_path(name: &str, is_directory: bool) -> Result<String, ArchiveError> {
    let path = if is_directory {
        name.strip_suffix('/').ok_or(ArchiveError::InvalidEntryPath)?
    } else {
        name
    };
    validate_resource_path(path).map_err(|_| ArchiveError::InvalidEntryPath)?;
    Ok(path.to_owned())
}

/// Inspect and stream-validate an in-memory ZIP archive.
///
/// The caller must obtain the input from a bounded staging layer. This function
/// additionally enforces the compressed-size cap before parsing. No entry is
/// written to disk and no unbounded decompression allocation is performed.
pub fn validate_zip_archive(bytes: &[u8]) -> Result<ValidatedArchive, ArchiveError> {
    if bytes.is_empty() {
        return Err(ArchiveError::EmptyArchive);
    }
    if bytes.len() > MAX_COMPRESSED_ARCHIVE_BYTES {
        return Err(ArchiveError::ArchiveTooLarge);
    }

    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| ArchiveError::InvalidArchive)?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(ArchiveError::TooManyEntries);
    }

    let mut seen = HashSet::with_capacity(archive.len());
    let mut entries = Vec::with_capacity(archive.len());
    let mut total_uncompressed = 0_u64;

    for index in 0..archive.len() {
        let mut file = archive.by_index(index).map_err(|_| ArchiveError::InvalidArchive)?;
        if file.is_symlink() {
            return Err(ArchiveError::UnsupportedEntry);
        }

        let is_directory = file.is_dir();
        let path = normalized_entry_path(file.name(), is_directory)?;
        if !seen.insert(path.clone()) {
            return Err(ArchiveError::DuplicateEntryPath);
        }

        let declared_size = file.size();
        let compressed_size = file.compressed_size();
        if is_directory && declared_size != 0 {
            return Err(ArchiveError::UnsupportedEntry);
        }
        if !is_directory && declared_size > MAX_UNCOMPRESSED_ENTRY_BYTES {
            return Err(ArchiveError::EntryTooLarge);
        }
        if declared_size > MAX_TOTAL_UNCOMPRESSED_BYTES.saturating_sub(total_uncompressed) {
            return Err(ArchiveError::TotalUncompressedTooLarge);
        }

        let read_limit = declared_size.min(MAX_TOTAL_UNCOMPRESSED_BYTES).saturating_add(1);
        let mut limited = (&mut file).take(read_limit);
        let mut buffer = [0_u8; 8 * 1024];
        let mut actual_size = 0_u64;
        loop {
            let read = limited.read(&mut buffer).map_err(|_| ArchiveError::InvalidArchive)?;
            if read == 0 {
                break;
            }
            actual_size = actual_size.saturating_add(read as u64);
            if actual_size > declared_size {
                return Err(ArchiveError::EntrySizeMismatch);
            }
            if actual_size > MAX_UNCOMPRESSED_ENTRY_BYTES && !is_directory {
                return Err(ArchiveError::EntryTooLarge);
            }
            if actual_size > MAX_TOTAL_UNCOMPRESSED_BYTES.saturating_sub(total_uncompressed) {
                return Err(ArchiveError::TotalUncompressedTooLarge);
            }
        }

        if actual_size != declared_size {
            return Err(ArchiveError::EntrySizeMismatch);
        }
        total_uncompressed = total_uncompressed.checked_add(actual_size)
            .ok_or(ArchiveError::TotalUncompressedTooLarge)?;

        entries.push(ValidatedArchiveEntry {
            path,
            uncompressed_bytes: actual_size,
            compressed_bytes: compressed_size,
            is_directory,
        });
    }

    Ok(ValidatedArchive { entries, total_uncompressed_bytes: total_uncompressed })
}

/// Validate a bounded ZIP archive and its root `manifest.json`.
///
/// Manifest paths must resolve to regular archive entries. This function does
/// not decode images, extract files, or activate resources.
pub fn validate_resource_pack(bytes: &[u8]) -> Result<ValidatedResourcePack, ArchiveError> {
    let archive = validate_zip_archive(bytes)?;
    let manifest_entry = archive.entries.iter()
        .find(|entry| entry.path == "manifest.json")
        .ok_or(ArchiveError::MissingManifest)?;
    if manifest_entry.is_directory {
        return Err(ArchiveError::ManifestIsDirectory);
    }

    // Re-open the archive only after structural validation, then read the
    // already-bounded manifest entry into a buffer capped by MAX_MANIFEST_BYTES.
    let mut zip = ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| ArchiveError::InvalidArchive)?;
    let manifest_file = zip.by_name("manifest.json")
        .map_err(|_| ArchiveError::MissingManifest)?;
    if manifest_file.size() > crate::resources::MAX_MANIFEST_BYTES as u64 {
        return Err(ArchiveError::InvalidManifest);
    }
    let mut manifest_bytes = Vec::with_capacity(manifest_file.size() as usize);
    manifest_file.take((crate::resources::MAX_MANIFEST_BYTES + 1) as u64)
        .read_to_end(&mut manifest_bytes)
        .map_err(|_| ArchiveError::InvalidArchive)?;
    let manifest = ResourceManifest::parse(&manifest_bytes)
        .map_err(|_| ArchiveError::InvalidManifest)?;

    for texture in &manifest.textures {
        let entry = archive.entries.iter()
            .find(|entry| entry.path == texture.file)
            .ok_or(ArchiveError::MissingManifestResource)?;
        if entry.is_directory {
            return Err(ArchiveError::ManifestResourceIsDirectory);
        }
    }

    Ok(ValidatedResourcePack { archive, manifest })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_zip(items: &[(&str, &[u8])]) -> Vec<u8> {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        for (name, contents) in items {
            writer.start_file(*name, SimpleFileOptions::default()).unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn accepts_small_valid_archive_and_reports_bounded_metadata() {
        let bytes = make_zip(&[
            ("manifest.json", br#"{"format_version":1}"#),
            ("textures/stone.png", b"png-data"),
        ]);
        let archive = validate_zip_archive(&bytes).expect("valid archive");
        assert_eq!(archive.entries.len(), 2);
        assert_eq!(archive.total_uncompressed_bytes, 28);
        assert!(archive.entries.iter().any(|entry| entry.path == "textures/stone.png"));
    }


    #[test]
    fn validates_manifest_and_referenced_archive_entries() {
        let manifest = br#"{"format_version":1,"pack_id":"rustcraft:test","textures":[{"id":"rustcraft:block/stone","file":"textures/stone.png"}]}"#;
        let bytes = make_zip(&[("manifest.json", manifest), ("textures/stone.png", b"png")]);
        let pack = validate_resource_pack(&bytes).expect("valid resource pack");
        assert_eq!(pack.manifest.pack_id.as_str(), "rustcraft:test");
        assert_eq!(pack.manifest.textures.len(), 1);
    }

    #[test]
    fn rejects_missing_or_invalid_manifest() {
        let missing = make_zip(&[("textures/stone.png", b"png")]);
        assert_eq!(validate_resource_pack(&missing), Err(ArchiveError::MissingManifest));
        let invalid = make_zip(&[("manifest.json", b"{bad json")]);
        assert_eq!(validate_resource_pack(&invalid), Err(ArchiveError::InvalidManifest));
    }

    #[test]
    fn rejects_manifest_references_to_missing_archive_entries() {
        let manifest = br#"{"format_version":1,"pack_id":"rustcraft:test","textures":[{"id":"rustcraft:block/stone","file":"textures/missing.png"}]}"#;
        let bytes = make_zip(&[("manifest.json", manifest)]);
        assert_eq!(validate_resource_pack(&bytes), Err(ArchiveError::MissingManifestResource));
    }


    #[test]
    fn rejects_manifest_directory_instead_of_regular_file() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.add_directory("manifest.json/", SimpleFileOptions::default()).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_resource_pack(&bytes), Err(ArchiveError::ManifestIsDirectory));
    }

    #[test]
    fn rejects_texture_reference_that_resolves_to_directory() {
        let manifest = br#"{"format_version":1,"pack_id":"rustcraft:test","textures":[{"id":"rustcraft:block/stone","file":"textures/stone"}]}"#;
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.start_file("manifest.json", SimpleFileOptions::default()).unwrap();
        writer.write_all(manifest).unwrap();
        writer.add_directory("textures/stone/", SimpleFileOptions::default()).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_resource_pack(&bytes), Err(ArchiveError::ManifestResourceIsDirectory));
    }

    #[test]
    fn rejects_directory_entries_with_payload() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.start_file("folder/", SimpleFileOptions::default()).unwrap();
        writer.write_all(b"unexpected directory payload").unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_zip_archive(&bytes), Err(ArchiveError::UnsupportedEntry));
    }

    #[test]
    fn rejects_archive_entry_count_above_limit() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        for index in 0..=MAX_ARCHIVE_ENTRIES {
            writer.start_file(format!("f{index}"), SimpleFileOptions::default()).unwrap();
            writer.write_all(b"x").unwrap();
        }
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_zip_archive(&bytes), Err(ArchiveError::TooManyEntries));
    }

    #[test]
    fn rejects_empty_oversized_and_malformed_archives() {
        assert_eq!(validate_zip_archive(&[]), Err(ArchiveError::EmptyArchive));
        let oversized = vec![0_u8; MAX_COMPRESSED_ARCHIVE_BYTES + 1];
        assert_eq!(validate_zip_archive(&oversized), Err(ArchiveError::ArchiveTooLarge));
        assert_eq!(validate_zip_archive(b"not a zip"), Err(ArchiveError::InvalidArchive));
    }

    #[test]
    fn rejects_traversal_absolute_and_backslash_paths() {
        for name in ["../secret", "/absolute", "textures/../../secret", "C:/secret", "textures\\secret"] {
            let bytes = make_zip(&[(name, b"x")]);
            assert_eq!(validate_zip_archive(&bytes), Err(ArchiveError::InvalidEntryPath), "{name}");
        }
    }

    #[test]
    fn rejects_entries_over_per_file_limit_before_reading_payload() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.start_file("large.bin", SimpleFileOptions::default()).unwrap();
        let chunk = vec![0_u8; 64 * 1024];
        for _ in 0..((MAX_UNCOMPRESSED_ENTRY_BYTES / chunk.len() as u64) + 1) {
            writer.write_all(&chunk).unwrap();
        }
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_zip_archive(&bytes), Err(ArchiveError::EntryTooLarge));
    }
}
