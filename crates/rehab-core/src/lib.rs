//! Local source discovery shared by the CLI and the desktop bridge.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SourceCounts {
    pub markdown: u64,
    pub html: u64,
}

/// Counts Markdown and HTML files below a directory, including nested bundles.
/// Entries that are symbolic links are skipped. A read error fails the scan.
pub fn count_sources(root: &Path) -> io::Result<SourceCounts> {
    let mut counts = SourceCounts::default();
    let mut pending = vec![root.to_path_buf()];

    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                let ext = path.extension().and_then(OsStr::to_str).unwrap_or("");
                if ext.eq_ignore_ascii_case("md") {
                    counts.markdown += 1;
                } else if ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm") {
                    counts.html += 1;
                }
            }
        }
    }
    Ok(counts)
}
