use std::ffi::{CStr, c_char};
use std::io::ErrorKind;
use std::path::Path;

#[repr(C)]
pub struct RehabSourceCounts {
    pub markdown: u64,
    pub html: u64,
}

/// Implements the status and ownership contract in include/rehab_ffi.h.
///
/// # Safety
/// A non-null `path` must point to a readable, NUL-terminated string.
/// A non-null `output` must be aligned and writable for one RehabSourceCounts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rehab_count_sources(
    path: *const c_char,
    output: *mut RehabSourceCounts,
) -> i32 {
    if path.is_null() || output.is_null() {
        return 1;
    }
    // SAFETY: The caller supplies a readable NUL-terminated buffer.
    let Ok(path) = unsafe { CStr::from_ptr(path) }.to_str() else {
        return 1;
    };
    if path.is_empty() {
        return 1;
    }
    match rehab_core::count_sources(Path::new(path)) {
        Ok(counts) => {
            // SAFETY: The caller supplies aligned, writable output storage.
            unsafe {
                output.write(RehabSourceCounts {
                    markdown: counts.markdown,
                    html: counts.html,
                });
            }
            0
        }
        Err(error) if error.kind() == ErrorKind::NotFound => 2,
        Err(_) => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn rejects_invalid_input_without_writing_output() {
        let mut counts = RehabSourceCounts {
            markdown: 7,
            html: 9,
        };
        let invalid_utf8 = c"\xff";
        // SAFETY: Each input is either null or valid storage for the stated type.
        unsafe {
            assert_eq!(rehab_count_sources(ptr::null(), &mut counts), 1);
            assert_eq!(rehab_count_sources(c".".as_ptr(), ptr::null_mut()), 1);
            assert_eq!(rehab_count_sources(c"".as_ptr(), &mut counts), 1);
            assert_eq!(rehab_count_sources(invalid_utf8.as_ptr(), &mut counts), 1);
        }
        assert_eq!((counts.markdown, counts.html), (7, 9));
    }
}
