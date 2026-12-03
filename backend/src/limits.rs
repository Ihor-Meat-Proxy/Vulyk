//! Shared upload / parse ceilings (import + large ingest payloads).

/// Soft ceiling for uploaded import files and Cucumber JSON ingest bodies.
pub const MAX_UPLOAD_BYTES: usize = 32 * 1024 * 1024;

/// Max data rows (CSV / sheet rows) accepted in one import.
pub const MAX_IMPORT_ROWS: usize = 100_000;

/// Max case drafts produced by one import preview/run.
pub const MAX_IMPORT_CASES: usize = 20_000;

/// Per-cell character cap (matches classic XLS cell limit).
pub const MAX_CELL_CHARS: usize = 32_767;

/// Max uncompressed bytes when reading ZIP-based containers (xlsx / feature zip).
pub const MAX_ZIP_UNCOMPRESSED_BYTES: u64 = 128 * 1024 * 1024;

/// Max steps retained per imported case.
pub const MAX_STEPS_PER_CASE: usize = 2_000;

use crate::error::{AppError, AppResult};

pub fn enforce_upload_size(len: usize) -> AppResult<()> {
    if len > MAX_UPLOAD_BYTES {
        return Err(AppError::PayloadTooLarge(format!(
            "import file exceeds {MAX_UPLOAD_BYTES} bytes"
        )));
    }
    Ok(())
}

pub fn enforce_case_count(total: usize) -> AppResult<()> {
    if total > MAX_IMPORT_CASES {
        return Err(AppError::BadRequest(format!(
            "import has {total} cases; max is {MAX_IMPORT_CASES}"
        )));
    }
    Ok(())
}

pub fn enforce_row_count(rows: usize) -> AppResult<()> {
    if rows > MAX_IMPORT_ROWS {
        return Err(AppError::BadRequest(format!(
            "import has {rows} rows; max is {MAX_IMPORT_ROWS}"
        )));
    }
    Ok(())
}

pub fn enforce_cell_chars(value: &str) -> AppResult<()> {
    if value.chars().count() > MAX_CELL_CHARS {
        return Err(AppError::BadRequest(format!(
            "cell exceeds {MAX_CELL_CHARS} characters"
        )));
    }
    Ok(())
}

/// Reject ZIP / OOXML containers whose declared uncompressed size looks like a zip bomb.
pub fn enforce_zip_bomb(bytes: &[u8]) -> AppResult<()> {
    if bytes.len() < 4 || &bytes[..2] != b"PK" {
        return Ok(());
    }
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| AppError::BadRequest(format!("invalid zip/xlsx archive: {e}")))?;
    let mut total: u64 = 0;
    for i in 0..archive.len() {
        let file = archive
            .by_index(i)
            .map_err(|e| AppError::BadRequest(format!("zip entry {i}: {e}")))?;
        total = total.saturating_add(file.size());
        if total > MAX_ZIP_UNCOMPRESSED_BYTES {
            return Err(AppError::PayloadTooLarge(format!(
                "zip uncompressed size exceeds {MAX_ZIP_UNCOMPRESSED_BYTES} bytes"
            )));
        }
    }
    Ok(())
}

/// Detect a coarse format id from filename extension and/or magic bytes.
pub fn detect_format(filename: Option<&str>, bytes: &[u8]) -> Option<&'static str> {
    if let Some(name) = filename {
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "csv" | "tsv" => return Some("csv"),
            "json" => return Some("json"),
            "xml" => return Some("xml"),
            "feature" | "gherkin" => return Some("feature"),
            "xls" => return Some("xls"),
            "xlsx" | "xlsm" => return Some("xlsx"),
            "zip" => return Some("zip"),
            _ => {}
        }
    }
    detect_format_magic(bytes)
}

pub fn detect_format_magic(bytes: &[u8]) -> Option<&'static str> {
    let trimmed = strip_bom(bytes);
    if trimmed.starts_with(b"<?xml") || trimmed.starts_with(b"<") {
        return Some("xml");
    }
    if trimmed.starts_with(b"{") || trimmed.starts_with(b"[") {
        return Some("json");
    }
    if bytes.len() >= 8 && &bytes[..8] == b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" {
        return Some("xls");
    }
    if bytes.len() >= 2 && &bytes[..2] == b"PK" {
        return Some("xlsx");
    }
    if looks_like_csv(trimmed) {
        return Some("csv");
    }
    if looks_like_feature(trimmed) {
        return Some("feature");
    }
    None
}

fn strip_bom(bytes: &[u8]) -> &[u8] {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        &bytes[2..]
    } else {
        bytes
    }
}

fn looks_like_csv(bytes: &[u8]) -> bool {
    let sample = std::str::from_utf8(bytes.get(..512).unwrap_or(bytes)).unwrap_or("");
    let first = sample.lines().next().unwrap_or("");
    first.contains(',') || first.contains(';') || first.contains('\t')
}

fn looks_like_feature(bytes: &[u8]) -> bool {
    let sample = std::str::from_utf8(bytes.get(..1024).unwrap_or(bytes)).unwrap_or("");
    sample.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("Feature:") || t.starts_with("# language:")
    })
}

/// Return 415 when the declared format conflicts with magic bytes / extension.
pub fn enforce_format_match(format: &str, filename: Option<&str>, bytes: &[u8]) -> AppResult<()> {
    let format = format.to_ascii_lowercase();
    if let Some(name) = filename {
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let ext_ok = match format.as_str() {
            "csv" => matches!(ext.as_str(), "csv" | "tsv" | "txt" | ""),
            "json" => matches!(ext.as_str(), "json" | "txt" | ""),
            "xml" => matches!(ext.as_str(), "xml" | "txt" | ""),
            "feature" | "gherkin" => matches!(ext.as_str(), "feature" | "gherkin" | "txt" | ""),
            "xls" => matches!(ext.as_str(), "xls" | ""),
            "xlsx" => matches!(ext.as_str(), "xlsx" | "xlsm" | ""),
            "zip" => matches!(ext.as_str(), "zip" | ""),
            "api" => true,
            _ => true,
        };
        if !ext.is_empty() && !ext_ok {
            return Err(AppError::UnsupportedMediaType(format!(
                "file extension .{ext} does not match format {format}"
            )));
        }
    }

    if bytes.is_empty() {
        return Ok(());
    }

    let magic = detect_format_magic(bytes);
    let magic_ok = match (format.as_str(), magic) {
        ("xls", Some("xls")) => true,
        ("xlsx" | "zip", Some("xlsx") | Some("zip")) => true,
        ("xml", Some("xml") | None) => true,
        ("json", Some("json") | None) => true,
        ("csv", Some("csv") | Some("json") | None) => true, // csv has weak magic
        ("feature" | "gherkin", Some("feature") | None) => true,
        ("api", _) => true,
        (_, None) => true,
        _ => false,
    };
    if !magic_ok {
        return Err(AppError::UnsupportedMediaType(format!(
            "file content does not match format {format}"
        )));
    }

    if matches!(format.as_str(), "xlsx" | "xlsm" | "zip") || magic == Some("xlsx") {
        enforce_zip_bomb(bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_oversized_upload() {
        let err = enforce_upload_size(MAX_UPLOAD_BYTES + 1).unwrap_err();
        assert!(matches!(err, AppError::PayloadTooLarge(_)));
    }

    #[test]
    fn detects_xml_and_ole_magic() {
        assert_eq!(detect_format_magic(b"<?xml version=\"1.0\"?>"), Some("xml"));
        assert_eq!(
            detect_format_magic(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1rest"),
            Some("xls")
        );
        assert_eq!(detect_format_magic(b"PK\x03\x04rest"), Some("xlsx"));
    }

    #[test]
    fn extension_mismatch_is_415() {
        let err = enforce_format_match("xml", Some("cases.csv"), b"<a/>").unwrap_err();
        assert!(matches!(err, AppError::UnsupportedMediaType(_)));
    }

    #[test]
    fn zip_bomb_guard_reads_local_headers() {
        // Minimal non-zip PK prefix is rejected as invalid zip when enforced.
        let err = enforce_zip_bomb(b"PK\x03\x04not-a-real-zip").unwrap_err();
        assert!(matches!(err, AppError::BadRequest(_)));
    }
}
