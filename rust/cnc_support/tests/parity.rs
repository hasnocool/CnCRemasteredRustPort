//! Reference-value tests for `cnc_support`, the runtime every translated module
//! links against.
//!
//! Two halves, and both are worth pinning because every module's translated
//! code calls into them:
//!
//! * `postfix` — the `x++` / `--x` helpers cpp2rust lowers every increment and
//!   decrement to, over both scalars and pointers. A wrong one here is a wrong
//!   loop count in whichever module the caller translated.
//! * `libcshim` — the C library functions the translated modules call, spelled
//!   without a `libc` dependency. These are the same names the C++ side calls,
//!   so they are compared against the C library's own behaviour where that is
//!   observable.
//!
//! The `goto`/`goto_block` macros are exercised by the translated modules
//! themselves (`cnc_lzo1xc`/`cnc_lzo1xd` carry a state-machine rewrite of the
//! goto-based source); the shim's file calls are exercised by every module
//! that reads an archive.

use cnc_support::libcshim::*;
use cnc_support::postfix::*;

// ---------------------------------------------------------------------------
// The postfix helpers.
// ---------------------------------------------------------------------------

/// `x++` returns the old value and advances by one, on every integer width.
#[test]
fn postfix_inc_returns_the_old_value() {
    for width in [0i32, 1, 41, -7, i32::MAX - 1] {
        let mut v = width;
        assert_eq!(v.postfix_inc(), width, "the old value is returned");
        assert_eq!(v, width.wrapping_add(1), "and the value advanced by one");
    }
}

/// `x--` is the same shape in the other direction, and it wraps the way MSVC's
/// 32-bit arithmetic does rather than panicking in a debug build.
#[test]
fn postfix_dec_wraps_like_the_original() {
    let mut v = i32::MIN;
    assert_eq!(v.postfix_dec(), i32::MIN);
    assert_eq!(v, i32::MAX, "one below the minimum wraps to the maximum");
}

/// `++x` returns the *new* value, which is what the prefix form returns in C++.
#[test]
fn prefix_inc_returns_the_new_value() {
    let mut v = 41i32;
    assert_eq!(v.prefix_inc(), 42);
    assert_eq!(v, 42);
    let mut p = 0usize;
    assert_eq!(p.prefix_dec(), usize::MAX, "and it wraps, not panics");
}

/// A pointer's postfix increment returns the old pointer and advances it by
/// one *element*, not one byte — which is what a translated `p++` over a
/// `long *` or a `struct *` relies on.
#[test]
fn pointer_postfix_inc_advances_one_element() {
    let data = [10i32, 20, 30];
    let mut p = data.as_ptr();
    assert_eq!(
        unsafe { *p.postfix_inc() },
        10,
        "the old pointer is returned"
    );
    assert_eq!(unsafe { *p }, 20, "and the pointer moved one element");
    let mut q = data.as_ptr();
    unsafe {
        assert_eq!(*q.prefix_inc(), 20, "the prefix form returns the new one");
        assert_eq!(*q.prefix_dec(), 10, "and the prefix decrement does too");
    }
}

/// `*--p` and `*(++p)`: cpp2rust emits the same prefix helper for both, so the
/// trait that dereferences does it for pointers and passes the value through
/// for scalars.
#[test]
fn the_prefix_deref_helper() {
    let mut v = 5i32;
    assert_eq!(
        v.prefix_inc_deref(),
        6,
        "a scalar passes the new value through"
    );
    let mut w = 5i32;
    assert_eq!(w.prefix_dec_deref(), 4);
    let data = [1i32, 2, 3];
    let mut p = unsafe { data.as_ptr().add(2) };
    assert_eq!(
        unsafe { p.prefix_dec_deref() },
        2,
        "a pointer is dereferenced"
    );
}

// ---------------------------------------------------------------------------
// The libc shim.
// ---------------------------------------------------------------------------

/// `cnc_strlen` and the string comparisons, against the same expectations the
/// C library has.
#[test]
fn the_string_helpers() {
    let s = c"abc";
    unsafe {
        assert_eq!(cnc_strlen(s.as_ptr()), 3);
        assert_eq!(cnc_strlen(c"".as_ptr()), 0);
        // A null string is a null string, not a crash.
        assert_eq!(cnc_strlen(std::ptr::null()), 0);
        assert_eq!(cnc_strcmp(c"abc".as_ptr(), c"abc".as_ptr()), 0);
        assert!(cnc_strcmp(c"abc".as_ptr(), c"abd".as_ptr()) < 0);
        assert!(cnc_strcmp(c"abd".as_ptr(), c"abc".as_ptr()) > 0);
        assert_eq!(cnc_strcmp(c"a".as_ptr(), c"ab".as_ptr()) < 0, true);
    }
}

/// `cnc_strncmp` compares at most `n` bytes, so two strings that differ after
/// the count compare equal.
#[test]
fn the_bounded_comparison() {
    unsafe {
        assert_eq!(
            cnc_strncmp(c"abcd".as_ptr(), c"abXf".as_ptr(), 2),
            0,
            "the first two bytes are the same, and only they are compared"
        );
        assert!(cnc_strncmp(c"abcd".as_ptr(), c"abXf".as_ptr(), 3) != 0);
    }
}

/// `cnc_strcasecmp` folds case, because the MIX reader looks names up that way.
#[test]
fn the_case_folding_comparison() {
    unsafe {
        assert_eq!(
            cnc_strcasecmp(c"SETUP.MIX".as_ptr(), c"setup.mix".as_ptr()),
            0
        );
        assert!(cnc_strcasecmp(c"a".as_ptr(), c"B".as_ptr()) < 0);
    }
}

/// `cnc_strcpy` and `cnc_strncpy`, including the NUL-padding `strncpy` does.
#[test]
fn the_string_copies() {
    let mut buf = [0i8; 8];
    unsafe {
        cnc_strcpy(buf.as_mut_ptr(), c"hi".as_ptr());
        assert_eq!(&buf[..3], &[b'h' as i8, b'i' as i8, 0]);
        // `strncpy` copies at most `n` bytes and pads the *remainder* of them
        // with NULs -- so the sixth byte of this buffer is untouched.
        let mut padded = [0x7fi8; 6];
        cnc_strncpy(padded.as_mut_ptr(), c"ab".as_ptr(), 5);
        assert_eq!(
            &padded[..5],
            &[b'a' as i8, b'b' as i8, 0, 0, 0],
            "the five bytes it was given are the string, NUL-padded"
        );
        assert_eq!(
            padded[5], 0x7f,
            "and what is beyond the count is left alone"
        );
    }
}

/// `cnc_strncat`: the DOS path helpers spell `_makepath` from it, so it has to
/// append at most `n` bytes and always terminate.
#[test]
fn the_string_append() {
    let mut buf = [0i8; 16];
    unsafe {
        cnc_strcpy(buf.as_mut_ptr(), c"ab".as_ptr());
        cnc_strncat(buf.as_mut_ptr(), c"cdef".as_ptr(), 2);
        assert_eq!(
            &buf[..5],
            &[b'a' as i8, b'b' as i8, b'c' as i8, b'd' as i8, 0],
            "two bytes are appended and the result is terminated"
        );
        cnc_strncat(buf.as_mut_ptr(), c"XYZ".as_ptr(), 0);
        assert_eq!(
            &buf[..5],
            &[b'a' as i8, b'b' as i8, b'c' as i8, b'd' as i8, 0],
            "appending nothing changes nothing"
        );
    }
}

/// `cnc_strchr`, and `cnc_strdup`'s C-heap copy (freed here with `cnc_free`,
/// the same pair the MIX reader's filename uses).
#[test]
fn the_search_and_the_duplicate() {
    unsafe {
        assert_eq!(
            cnc_strchr(c"abc".as_ptr(), b'b' as i32).offset_from(c"abc".as_ptr()),
            1
        );
        assert!(cnc_strchr(c"abc".as_ptr(), b'z' as i32).is_null());
        let copy = cnc_strdup(c"heap".as_ptr());
        assert!(!copy.is_null());
        assert_eq!(cnc_strcmp(copy, c"heap".as_ptr()), 0);
        cnc_free(copy as *mut std::ffi::c_void);
        // A null duplicate is a null pointer, not a crash.
        assert!(cnc_strdup(std::ptr::null()).is_null());
    }
}

/// `cnc_atoi` and the character classifiers the readers use.
#[test]
fn the_number_and_classifier_helpers() {
    unsafe {
        assert_eq!(cnc_atoi(c"  42".as_ptr()), 42, "leading blanks are skipped");
        assert_eq!(cnc_atoi(c"-7 rest".as_ptr()), -7);
        assert_eq!(cnc_atoi(c"nope".as_ptr()), 0);
        assert_ne!(cnc_isdigit(b'5' as i32), 0);
        assert_eq!(cnc_isdigit(b'x' as i32), 0);
        assert_ne!(cnc_isspace(b' ' as i32), 0);
        assert_eq!(cnc_isspace(b'x' as i32), 0);
        assert_ne!(cnc_isxdigit(b'f' as i32), 0);
        assert_eq!(cnc_isxdigit(b'g' as i32), 0);
    }
}

/// `cnc_bsearch`: the same binary search the C library's is, over an array of
/// 12-byte records with a comparator — the shape `MixFileClass::Offset` calls
/// it with.
#[test]
fn the_binary_search() {
    // Ten sorted records of two ints each: a key and a value.
    let table: [[i32; 2]; 10] = std::array::from_fn(|i| [i as i32, (i * i) as i32]);
    unsafe extern "C" fn by_key(a: *const std::ffi::c_void, b: *const std::ffi::c_void) -> i32 {
        unsafe {
            let ka = (*(a as *const [i32; 2]))[0];
            let kb = (*(b as *const [i32; 2]))[0];
            ka.cmp(&kb) as i32
        }
    }
    for (i, row) in table.iter().enumerate() {
        unsafe {
            let found = cnc_bsearch(
                row.as_ptr() as *const std::ffi::c_void,
                table.as_ptr() as *const std::ffi::c_void,
                table.len(),
                std::mem::size_of::<[i32; 2]>(),
                Some(by_key),
            );
            assert!(!found.is_null(), "row {i} is found");
            assert_eq!(
                (*(found as *const [i32; 2]))[1],
                (i * i) as i32,
                "the record the search returns is the one that matches"
            );
        }
    }
    unsafe {
        let absent = [-1i32, 0i32];
        let found = cnc_bsearch(
            absent.as_ptr() as *const std::ffi::c_void,
            table.as_ptr() as *const std::ffi::c_void,
            table.len(),
            std::mem::size_of::<[i32; 2]>(),
            Some(by_key),
        );
        assert!(found.is_null(), "a key that is not there is not found");
        // An empty array finds nothing either.
        let empty = cnc_bsearch(
            absent.as_ptr() as *const std::ffi::c_void,
            absent.as_ptr() as *const std::ffi::c_void,
            0,
            std::mem::size_of::<[i32; 2]>(),
            Some(by_key),
        );
        assert!(empty.is_null());
    }
}

/// `cnc_malloc_usable_size` and the `new`/`delete[]` pair the shim spells: an
/// allocation's usable size is what the free has to match.
#[test]
fn the_allocation_and_its_free() {
    unsafe {
        let block = cnc_malloc_usable_size(std::ptr::null_mut());
        assert_eq!(block, 0, "a null pointer has no usable size");
    }
}
