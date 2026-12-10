//! `CCFileClass` from `TIBERIANDAWN/CCFILE.CPP`, checked against the shipped
//! source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/ccfile_td_diff.cpp`.
//!
//! The TD copy keeps the four mixfile fields explicit, and each route is
//! pinned:
//!
//! * a resident member sets `Pointer`/`Length` and `Read` copies out of RAM
//!   (`CCFILE.CPP:219-227`);
//! * a member of an archive on disk sets `FromDisk`, and `Read` seeks the
//!   archive to `Start + Position` before each read (`:234-246`);
//! * a name in no mixfile falls through to the base (`:257-259`);
//! * `Seek` clamps the virtual position to `[0, Length]` (`:279-293`);
//! * `Close` clears all five fields (`:388-397`).
//!
//! The extraction's `MixFileClass::Offset` is the synthetic probe documented in
//! `cpp/extracted/ccfile_td/ccfilestub.h`: ``MIX!`` = a resident member,
//! ``MIXDISK!`` + a path = a member of that archive on disk.

use cnc_ccfile_td::*;
use std::ffi::{c_char, c_void, CString};
use std::fs;
use std::path::PathBuf;

const READ_MODE: i32 = 1;

fn workdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cnc_ccfile_td_{}_{}_{}",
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

fn cname(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn name_ptr(s: &CString) -> *const c_char {
    s.as_ptr()
}

/// The constructor sets the five fields and the name (`CCFILE.CPP:120-152`).
#[test]
fn the_constructor_clears_the_five_fields() {
    let n = cname("MIX!ctor");
    let f = unsafe { GameFile::new_named(name_ptr(&n)) };
    let (from_disk, pointer, start, position, length) = f.state();
    assert!(!from_disk);
    assert!(pointer.is_null());
    assert_eq!((start, position, length), (0, 0, 0));
    assert!(!f.is_open());
    assert!(!f.is_pointer_resident());
}

/// A plain file falls through to the base (`CCFILE.CPP:257-259`).
#[test]
fn a_plain_file_falls_through_to_the_disk() {
    let dir = workdir("plain");
    let path = dir.join("plain.bin");
    fs::write(&path, b"abcdefgh").unwrap();
    let n = cname(path.to_str().unwrap());
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(f.is_available(false));
    assert!(f.open(READ_MODE));
    assert!(f.is_open());
    assert_eq!(f.size(), 8);
    let mut buf = [0u8; 8];
    assert_eq!(unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 8) }, 8);
    assert_eq!(&buf, b"abcdefgh");
    assert_eq!(f.seek(2, SEEK_SET), 2);
    let mut two = [0u8; 2];
    assert_eq!(unsafe { f.read(two.as_mut_ptr() as *mut c_void, 2) }, 2);
    assert_eq!(&two, b"cd");
}

/// A resident member: `Offset` fills `Pointer`/`Start`/`Length`, and `Read`
/// copies from RAM (`CCFILE.CPP:219-227`).
#[test]
fn a_resident_member_copies_from_ram() {
    let n = cname("MIX!member");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(f.is_available(false), "Offset reports it");
    assert!(f.open(READ_MODE));
    let (from_disk, pointer, start, position, length) = f.state();
    assert!(!from_disk, "the resident branch does not set FromDisk");
    assert!(!pointer.is_null(), "Pointer is the RAM image");
    assert_eq!((start, position, length), (4, 0, 8));
    assert!(f.is_pointer_resident());
    assert!(f.is_open());
    assert_eq!(f.size(), 8, "Length");

    let mut buf = [0u8; 8];
    assert_eq!(unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 8) }, 8);
    assert_eq!(&buf, b"MIX-PAYL");
    let (_, _, _, position, _) = f.state();
    assert_eq!(position, 8, "Position += size");

    // Clamped to `Length - Position`.
    let mut none = [0u8; 4];
    assert_eq!(unsafe { f.read(none.as_mut_ptr() as *mut c_void, 4) }, 0);

    f.close();
    let (from_disk, pointer, start, position, length) = f.state();
    assert!(!from_disk);
    assert!(pointer.is_null());
    assert_eq!(
        (start, position, length),
        (0, 0, 0),
        "Close clears the fields"
    );
}

/// The seek arithmetic (`CCFILE.CPP:279-293`): the three origins, then `+pos`,
/// clamped to `[0, Length]`.
#[test]
fn a_mixfile_seek_clamps_to_the_length() {
    let n = cname("MIX!seek");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert!(f.open(READ_MODE));

    assert_eq!(f.seek(0, SEEK_SET), 0);
    assert_eq!(f.seek(3, SEEK_SET), 3);
    assert_eq!(f.seek(2, SEEK_CUR), 5);
    assert_eq!(f.seek(0, SEEK_END), 8);
    assert_eq!(f.seek(100, SEEK_SET), 8);
    assert_eq!(f.seek(-100, SEEK_CUR), 0);
}

/// A member of an archive on disk: `FromDisk` set, the object renamed back,
/// and each read seeks to `Start + Position` (`CCFILE.CPP:234-246`,
/// `:456-475`).
#[test]
fn a_disk_member_reads_through_the_archive() {
    let dir = workdir("diskmix");
    let archive = dir.join("ARCHIVE.MIX");
    // Four header bytes, then the eight-byte member the probe reports.
    fs::write(&archive, b"HDR!PAYLOAD!").unwrap();
    let requested = format!("MIXDISK!{}", archive.display());
    let n = cname(&requested);
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };

    assert!(f.is_available(false));
    assert!(f.open(READ_MODE));
    let (from_disk, pointer, start, position, length) = f.state();
    assert!(from_disk, "the archive is on disk");
    assert!(pointer.is_null(), "nothing in RAM");
    assert_eq!((start, position, length), (4, 0, 8));
    assert!(f.is_open());
    assert_eq!(f.size(), 8, "Length, not the archive's size");
    assert_eq!(f.bias(), (0, -1), "TD never biases the handle");

    let mut out = [0 as c_char; 512];
    assert!(unsafe { cnc_ccfile_td_file_name(&f, out.as_mut_ptr(), 512) } > 0);
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(out.as_ptr()) }
            .to_str()
            .unwrap(),
        requested,
        "Set_Name restored the requested name"
    );

    let mut buf = [0u8; 8];
    assert_eq!(unsafe { f.read(buf.as_mut_ptr() as *mut c_void, 8) }, 8);
    assert_eq!(&buf, b"PAYLOAD!");
    let (_, _, _, position, _) = f.state();
    assert_eq!(position, 8);

    // A second read starts from the updated `Start + Position`; both are 8, so
    // the clamp gives 0.
    let mut none = [0u8; 4];
    assert_eq!(unsafe { f.read(none.as_mut_ptr() as *mut c_void, 4) }, 0);
}

/// A name in no mixfile: absent, size 0, open fails.
#[test]
fn an_unknown_name_is_absent() {
    let _dir = workdir("unknown");
    let n = cname("nothere.bin");
    let mut f = unsafe { GameFile::new_named(name_ptr(&n)) };
    assert!(!f.is_available(false));
    assert_eq!(f.size(), 0);
    assert!(!f.open(READ_MODE));
    assert!(!f.is_open());
}

/// The ten-slot compatibility shim and `WWDOS_Shutdown` (`CCFILE.CPP:484-586`).
#[test]
fn the_compat_shim_opens_by_index() {
    let dir = workdir("compat");
    let path = dir.join("compat.bin");
    fs::write(&path, b"01234567").unwrap();
    let n = cname(path.to_str().unwrap());

    unsafe {
        assert_eq!(cnc_ccfile_td_find_file(name_ptr(&n)), 1, "Find_File");
        let h = cnc_ccfile_td_open_file(name_ptr(&n), READ_MODE);
        assert!(h >= 0, "a slot was free");
        assert_eq!(cnc_ccfile_td_file_size(h), 8);
        let mut buf = [0u8; 4];
        assert_eq!(
            cnc_ccfile_td_read_file(h, buf.as_mut_ptr() as *mut c_void, 4),
            4
        );
        assert_eq!(&buf, b"0123");
        assert_eq!(cnc_ccfile_td_seek_file(h, 4, SEEK_SET), 4);
        cnc_ccfile_td_close_file(h);
        assert_eq!(cnc_ccfile_td_file_size(h), 0);
        assert_eq!(
            cnc_ccfile_td_open_file(cname("missing.bin").as_ptr(), READ_MODE),
            -1
        );
        cnc_ccfile_td_wwdos_shutdown();
        cnc_ccfile_td_unfragment_file_cache();
        assert!(cnc_ccfile_td_load_alloc_data(name_ptr(&n)).is_null());
    }
}
