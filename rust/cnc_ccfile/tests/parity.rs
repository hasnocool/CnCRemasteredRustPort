//! `CCFileClass` from `REDALERT/CCFILE.CPP`, checked against the shipped
//! source.
//!
//! Every expectation is **read off the shipped function**, not guessed, and
//! each is also compared against the C++ extraction by
//! `cpp/harness/ccfile_diff.cpp` (`all ok: N checks, 0 failures`).
//!
//! The module routes four ways; each is pinned:
//!
//! * a not-in-any-mixfile name falls through to the ordinary file
//!   (`CCFILE.CPP:498-503`);
//! * a resident mixfile member is copied out of RAM, with `Position` advanced
//!   and the read clamped to `Data.Get_Size() - Position` (`:219-234`);
//! * a member of a mixfile on disk opens the archive, renames the object back,
//!   biases into the member and seeks to 0 (`:456-470`);
//! * the date/time routines recurse into the archive only when the base
//!   answered 0 (`:517-533`, `:552-568`).
//!
//! The extraction's `MixFileClass::Offset` is the synthetic probe documented in
//! `cpp/extracted/ccfile/ccfilestub.h`: ``MIX!`` = a resident member,
//! ``MIXDISK!`` = a member of `ARCHIVE.MIX` on disk.

use cnc_ccfile::*;
use std::ffi::{c_char, c_void, CString};
use std::fs;
use std::path::PathBuf;

const READ_MODE: i32 = 1;

/// One private directory per test, so the compat shim's ten slots and the
/// archive file cannot interact.
fn workdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cnc_ccfile_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_file(path: &PathBuf, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
}

fn cname(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn name_ptr(s: &CString) -> *const c_char {
    s.as_ptr()
}

/// `CCFileClass(char const *)` and `File_Name` (`CCFILE.CPP:56-60`): the
/// constructor sets `Position = 0` and calls `Set_Name`.
#[test]
fn the_constructor_sets_the_position_and_takes_the_name() {
    let dir = workdir("ctor");
    let path = dir.join("a.bin");
    write_file(&path, b"0123456789abcdef");
    let n = cname(path.to_str().unwrap());

    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert_eq!(f.position(), 0, "Position(0)");
    assert!(!f.is_open(), "a fresh object is closed");
    assert!(!f.is_resident(), "no mixfile member");
    let mut out = [0 as c_char; 260];
    let n_out = unsafe { cnc_ccfile_file_name(&f, out.as_mut_ptr(), 260) };
    assert!(n_out > 0);
    let copied = unsafe { std::ffi::CStr::from_ptr(out.as_ptr()) };
    assert_eq!(copied.to_str().unwrap(), path.to_str().unwrap());
}

/// The ordinary-file branch: availability, open, size, read, seek and close
/// (`CCFILE.CPP:498-503`, then the base).
#[test]
fn a_plain_file_falls_through_to_the_disk() {
    let dir = workdir("plain");
    let path = dir.join("plain.bin");
    write_file(&path, b"abcdefgh");
    let n = cname(path.to_str().unwrap());
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(!f.is_resident(), "not a mixfile member");
    assert!(f.is_available(false), "the disk has it");
    assert!(f.open(READ_MODE), "the base opens it");
    assert!(f.is_open());
    assert_eq!(f.size(), 8, "the file's bytes");
    let mut buf = [0u8; 8];
    let got = unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 8) };
    assert_eq!(got, 8);
    assert_eq!(&buf, b"abcdefgh");
    assert_eq!(f.seek(2, SEEK_SET), 2);
    let mut two = [0u8; 2];
    assert_eq!(unsafe { f.read(two.as_mut_ptr() as *mut c_void, 2) }, 2);
    assert_eq!(&two, b"cd");
    f.close();
    assert!(!f.is_open());
}

/// A resident mixfile member: `Open` points `Data` at the RAM image and
/// `Read` is a copy (`CCFILE.CPP:219-234`, `:466-468`).
#[test]
fn a_resident_mixfile_member_is_copied_from_ram() {
    let dir = workdir("resident");
    let n = cname("MIX!member");
    let _ = dir;
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(f.is_available(false), "Offset reports the member");
    assert!(f.open(READ_MODE));
    assert!(f.is_resident(), "Data points at the archive image");
    assert!(f.is_open(), "a resident member is open");
    assert_eq!(f.size(), 16, "Data.Get_Size()");

    let mut buf = [0u8; 16];
    let got = unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 16) };
    assert_eq!(got, 16);
    assert_eq!(&buf, b"MIX-PAYLOAD-0123");
    assert_eq!(f.position(), 16, "Position += size");

    // The read is clamped to `Data.Get_Size() - Position`; at the end it is 0.
    let mut none = [0u8; 4];
    assert_eq!(unsafe { f.read(none.as_mut_ptr() as *mut c_void, 4) }, 0);
    assert_eq!(f.position(), 16);
}

/// A resident member's `Seek` only moves the virtual position, from the three
/// shipped origins, and clamps to `[0, Data.Get_Size()]` (`:257-279`).
#[test]
fn a_resident_seek_moves_the_virtual_position_and_clamps() {
    let n = cname("MIX!seek");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert!(f.open(READ_MODE));

    assert_eq!(f.seek(0, SEEK_SET), 0);
    assert_eq!(f.seek(4, SEEK_SET), 4);
    assert_eq!(f.seek(2, SEEK_CUR), 6);
    assert_eq!(
        f.seek(0, SEEK_END),
        16,
        "SEEK_END starts at Data.Get_Size()"
    );
    assert_eq!(f.seek(100, SEEK_SET), 16, "clamped to the size");
    assert_eq!(f.seek(-100, SEEK_CUR), 0, "then +pos, clamped at 0");
}

/// A member of a mixfile on disk: `Open` opens the archive, renames the object
/// back to the requested name, biases into `[start, length)` and seeks to 0
/// (`CCFILE.CPP:456-470`).
#[test]
fn a_disk_mixfile_member_is_read_through_a_bias() {
    let dir = workdir("disk");
    let archive = dir.join("ARCHIVE.MIX");
    // Four header bytes, then the eight-byte member the probe reports at
    // offset 4.
    write_file(&archive, b"HDR!PAYLOAD!");
    let requested = format!("MIXDISK!{}", archive.display());
    let n = cname(&requested);
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(f.is_available(false), "Offset reports the member");
    assert!(f.open(READ_MODE), "the archive opened");
    assert!(!f.is_resident(), "it was not in RAM");
    assert!(f.is_open());
    assert_eq!(f.bias(), (4, 8), "Bias(start, length)");
    assert_eq!(f.position(), 0, "Seek(0, SEEK_SET)");

    // The name is the requested one, not the archive's.
    let mut out = [0 as c_char; 512];
    assert!(unsafe { cnc_ccfile_file_name(&f, out.as_mut_ptr(), 512) } > 0);
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(out.as_ptr()) }
            .to_str()
            .unwrap(),
        requested
    );

    assert_eq!(f.size(), 8, "the bias length, not the archive's size");
    let mut buf = [0u8; 8];
    assert_eq!(unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 8) }, 8);
    assert_eq!(&buf, b"PAYLOAD!");
}

/// `Size` of an unavailable, not-in-a-mixfile name is `Offset`'s reported
/// length (`CCFILE.CPP:305-309`), which is 0 for the probe's negative case.
#[test]
fn an_unknown_name_sizes_to_zero() {
    let _dir = workdir("unknown");
    let n = cname("nothere.bin");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert!(!f.is_available(false));
    assert_eq!(f.size(), 0);
    assert!(!f.open(READ_MODE));
    assert!(!f.is_open());
}

/// The date/time routines recurse into a nested archive only when the base
/// answered 0 (`CCFILE.CPP:517-533`, `:552-568`); the probe's `ARCHIVE.MIX`
/// lookup is negative, so both settle on the base's answer.
#[test]
fn the_date_time_routines_stop_at_the_probe() {
    let n = cname("MIX!dt");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert_eq!(f.get_date_time(), 0);
    assert!(f.set_date_time(0x1234), "the stub's Set_Date_Time is true");
}

/// The compatibility shim: ten slots, `Open_File` returns the first closed one,
/// `WWERROR` when every open fails, and the handle functions no-op at -1
/// (`CCFILE.CPP:590-660`).
#[test]
fn the_compat_shim_opens_by_index() {
    let dir = workdir("compat");
    let path = dir.join("compat.bin");
    write_file(&path, b"01234567");
    let n = cname(path.to_str().unwrap());

    unsafe {
        assert_eq!(cnc_ccfile_find_file(name_ptr(&n)), 1, "Find_File");
        let h = cnc_ccfile_open_file(name_ptr(&n), READ_MODE);
        assert_eq!(h, 0, "the first closed slot");
        assert!(h >= 0);
        assert_eq!(cnc_ccfile_file_size(h), 8, "File_Size through the slot");
        let mut buf = [0u8; 4];
        assert_eq!(
            cnc_ccfile_read_file(h, buf.as_mut_ptr() as *mut c_void, 4),
            4
        );
        assert_eq!(&buf, b"0123");
        assert_eq!(cnc_ccfile_seek_file(h, 4, SEEK_SET), 4);
        cnc_ccfile_close_file(h);
        assert_eq!(cnc_ccfile_file_size(h), 0, "closed slot reports 0");
        assert_eq!(
            cnc_ccfile_open_file(cname("missing.bin").as_ptr(), READ_MODE),
            -1,
            "WWERROR when the open fails"
        );
        cnc_ccfile_close_file(-1);
        cnc_ccfile_seek_file(-1, 0, SEEK_SET);
    }
}

/// `Load_Alloc_Data`'s overload is outside the closure; the extraction's stub
/// returns null, and `Unfragment_File_Cache` is empty (`CCFILE.CPP:668-700`).
#[test]
fn the_closure_stand_ins_are_the_empty_ones() {
    let n = cname("anything");
    unsafe {
        assert!(cnc_ccfile_load_alloc_data(name_ptr(&n)).is_null());
        cnc_ccfile_unfragment_file_cache();
    }
}
