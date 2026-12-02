use rehab_core::{SourceCounts, count_sources};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn counts_supported_files_and_skips_unrelated_entries() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("rehab-sources-{}-{nonce}", std::process::id()));
    fs::create_dir(&root).unwrap();
    assert_eq!(count_sources(&root).unwrap(), SourceCounts::default());
    fs::create_dir(root.join("nested.md")).unwrap();
    for name in [
        "A.MD",
        "nested.md/B.HtM",
        "C.HTML",
        "original.pdf",
        "notes.md.bak",
    ] {
        fs::write(root.join(name), b"fixture").unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&root, root.join("loop")).unwrap();

    let counts = count_sources(&root).unwrap();
    assert_eq!(
        counts,
        SourceCounts {
            markdown: 1,
            html: 2
        }
    );
    assert!(count_sources(&root.join("A.MD")).is_err());
    fs::remove_dir_all(root).unwrap();
}
