//! Platform-neutral, bounded ZIP archive inspection for user-selected packs.
//!
//! This module validates archive structure and streams every file entry through
//! bounded counters. It never extracts files or accesses the filesystem.

use std::collections::HashSet;
use std::io::{Cursor, Read};
use zip::ZipArchive;
use crate::resources::validate_resource_path;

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
        assert_eq!(archive.total_uncompressed_bytes, 27);
        assert!(archive.entries.iter().any(|entry| entry.path == "textures/stone.png"));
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
    fn rejects_duplicate_paths() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        writer.start_file("textures/stone.png", SimpleFileOptions::default()).unwrap();
        writer.write_all(b"one").unwrap();
        writer.start_file("textures/stone.png", SimpleFileOptions::default()).unwrap();
        writer.write_all(b"two").unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(validate_zip_archive(&bytes), Err(ArchiveError::DuplicateEntryPath));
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
