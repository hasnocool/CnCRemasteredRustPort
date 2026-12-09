//! `CDFileClass` from `TIBERIANDAWN/CDFILE.CPP`, checked against the shipped
//! source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/cdfile_td_diff.cpp`.
//!
//! The static search-path state (`First`, `RawPath`, the two CD drive slots) is
//! process-wide, so the tests that touch it serialise on one mutex and call
//! `reset_state` first.

use cnc_cdfile_td::*;
use std::ffi::{c_char, c_void, CStr, CString};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static PATHS: Mutex<()> = Mutex::new(());

fn workdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cnc_cdfile_td_{}_{}_{}",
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

fn name_of(file: &CDFile) -> String {
    let p = file.file_name();
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// `Is_Disk_Inserted` returns true, and the DOS probe is compiled out
/// (`CDFILE.CPP:54-63`).
#[test]
fn a_disk_is_always_inserted() {
    assert!(is_disk_inserted(0));
    assert!(is_disk_inserted(25));
    assert_eq!(free_get_cd_drive(), 0);
}

/// `CDFileClass(char const *)` stores a private copy and disables nothing
/// (`CDFILE.CPP:68-73`).
#[test]
fn the_named_constructor_takes_a_copy() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let n = cname("/tmp/cnc_cdfile_named_probe.bin");
    let mut file = unsafe { CDFile::new_named(n.as_ptr()) };
    assert_eq!(name_of(&file), "/tmp/cnc_cdfile_named_probe.bin");
    assert!(!file.is_open());
    assert!(!file.is_available(false));
}

/// `CDFileClass(void)` leaves no name and no open stream (`CDFILE.CPP:76-78`).
#[test]
fn the_default_constructor_has_no_name() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let mut file = CDFile::new();
    assert_eq!(name_of(&file), "");
    assert!(!file.is_open());
    assert!(!file.is_available(false));
}

/// `Set_Search_Drives` gives a path without a trailing separator one, adds it
/// to the chain, and reports found (`CDFILE.CPP:196-207, 229-238`).
#[test]
fn a_search_path_gets_its_trailing_separator() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    assert_eq!(set_search_drives("DATA"), 0);
    assert!(is_there_search_drives());
    assert_eq!(get_search_path(0).as_deref(), Some("DATA\\"));
    assert_eq!(get_search_path(1), None);
    // The unparsed list keeps the raw append (`:175-181`).
    assert_eq!(raw_path(), ";DATA");
    clear_search_drives();
    assert!(!is_there_search_drives());
}

/// A `?:` entry with no CD drive selected is ignored, and with nothing else in
/// the list the function reports "not found" (`CDFILE.CPP:209-226, 236-238`).
#[test]
fn a_question_mark_drive_without_a_cd_is_skipped() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    assert_eq!(set_search_drives("?:\\DATA"), 1);
    assert!(!is_there_search_drives());
    assert_eq!(get_search_path(0), None);
}

/// Multiple entries are separated at the semicolon and appended in order
/// (`CDFILE.CPP:183-235`).
#[test]
fn the_path_list_is_split_on_semicolons() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    assert_eq!(set_search_drives("ONE;TWO\\"), 0);
    assert_eq!(get_search_path(0).as_deref(), Some("ONE\\"));
    assert_eq!(get_search_path(1).as_deref(), Some("TWO\\"));
    assert_eq!(get_search_path(2), None);
}

/// `Set_CD_Drive` shifts the current drive into the last slot (`:260-264`).
#[test]
fn the_cd_drive_slots_shift() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    set_cd_drive(3);
    assert_eq!(get_cd_drive(), 3);
    assert_eq!(get_last_cd_drive(), 0);
    set_cd_drive(7);
    assert_eq!(get_cd_drive(), 7);
    assert_eq!(get_last_cd_drive(), 3);
}

/// `Add_Search_Drive` appends to the tail of the chain (`:283-310`).
#[test]
fn search_drives_append_to_the_tail() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    add_search_drive("FIRST/");
    add_search_drive("SECOND/");
    assert_eq!(get_search_path(0).as_deref(), Some("FIRST/"));
    assert_eq!(get_search_path(1).as_deref(), Some("SECOND/"));
    assert_eq!(get_search_path(2), None);
}

/// `Clear_Search_Drives` releases the chain and reports none (`:330-351`).
#[test]
fn clearing_the_search_drives_empties_the_chain() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    add_search_drive("A/");
    assert!(is_there_search_drives());
    clear_search_drives();
    assert!(!is_there_search_drives());
    assert_eq!(get_search_path(0), None);
}

/// `Set_Name` searches the path chain and keeps the resolved name
/// (`CDFILE.CPP:371-436`).
#[test]
fn set_name_finds_a_file_through_the_search_path() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("search");
    let found = dir.join("found.bin");
    fs::write(&found, b"x").unwrap();
    let prefix = format!("{}/", dir.to_str().unwrap());
    add_search_drive(&prefix);

    let n = cname("found.bin");
    let mut file = CDFile::new();
    let resolved = file.set_name(&n);
    assert!(!resolved.is_null());
    assert_eq!(name_of(&file), found.to_str().unwrap());
    assert!(file.is_available(false));
}

/// `Set_Name` with the search disabled leaves the plain name (`:377-380`).
#[test]
fn searching_disabled_skips_the_path_chain() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("disabled");
    fs::write(dir.join("found.bin"), b"x").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("found.bin");
    let mut file = CDFile::new();
    file.searching(false);
    file.set_name(&n);
    assert_eq!(name_of(&file), "found.bin");
    assert!(!file.is_available(false));
}

/// `Open(filename, rights)` searches only for read (`:447-485`).
#[test]
fn opening_for_read_goes_through_the_search_path() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("openread");
    fs::write(dir.join("data.bin"), b"abcdefgh").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("data.bin");
    let mut file = CDFile::new();
    assert!(file.open_named(&n, READ));
    assert!(file.is_open());
    assert_eq!(file.size(), 8);
    let mut buf = [0u8; 8];
    assert_eq!(file.read(buf.as_mut_ptr() as *mut c_void, 8), 8);
    assert_eq!(&buf, b"abcdefgh");
    assert_eq!(file.seek(2, SEEK_SET), 2);
    assert_eq!(file.read(buf.as_mut_ptr() as *mut c_void, 3), 3);
    assert_eq!(&buf[..3], b"cde");
    file.close();
    assert!(!file.is_open());
}

/// `Open(rights)` is the plain raw open of the current name (`:98-101`).
#[test]
fn the_rights_only_open_uses_the_current_name() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("openraw");
    let path = dir.join("raw.bin");
    fs::write(&path, b"12345").unwrap();
    let n = cname(path.to_str().unwrap());
    let mut file = unsafe { CDFile::new_named(n.as_ptr()) };
    assert!(file.is_available(false));
    assert!(file.open(READ));
    assert_eq!(file.size(), 5);
    file.close();
}

/// `Create` and `Delete` drive the base (`:98-101` plus `RAWFILE.CPP`).
#[test]
fn create_and_delete_a_real_file() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("create");
    let path = dir.join("made.bin");
    let n = cname(path.to_str().unwrap());
    let mut file = unsafe { CDFile::new_named(n.as_ptr()) };
    file.searching(false);
    assert!(file.create_file());
    assert!(path.exists());
    assert!(file.delete());
    assert!(!path.exists());
}

/// The named constructor resets only `RawPath`, not the chain
/// (`CDFILE.CPP:68-73`: `memset(RawPath, 0, ...)`).
#[test]
fn the_named_constructor_clears_the_raw_path_only() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    add_search_drive("KEEP/");
    assert_eq!(raw_path(), "");
    let n = cname("x");
    let _file = unsafe { CDFile::new_named(n.as_ptr()) };
    assert!(is_there_search_drives());
    assert_eq!(get_search_path(0).as_deref(), Some("KEEP/"));
    assert_eq!(raw_path(), "");
}

/// `Refresh_Search_Drives` clears and re-parses the saved list (`:118-122`).
#[test]
fn refresh_rebuilds_the_chain_from_raw_path() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    assert_eq!(set_search_drives("R1;R2"), 0);
    clear_search_drives();
    assert!(!is_there_search_drives());
    refresh_search_drives();
    assert_eq!(get_search_path(0).as_deref(), Some("R1\\"));
    assert_eq!(get_search_path(1).as_deref(), Some("R2\\"));
}

/// The C-ABI wrapper reads and writes the same object.
#[test]
fn the_c_abi_copies_the_name_out() {
    let _g = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    let dir = workdir("abi");
    let path = dir.join("abi.bin");
    fs::write(&path, b"z").unwrap();
    let n = cname(path.to_str().unwrap());
    let handle = unsafe { cnc_cdfile_td_create_named(n.as_ptr()) };
    let mut out = [0 as c_char; 256];
    let len = unsafe { cnc_cdfile_td_file_name(handle, out.as_mut_ptr(), 256) };
    assert_eq!(len as usize, path.to_str().unwrap().len());
    let text = unsafe { CStr::from_ptr(out.as_ptr()) }.to_str().unwrap();
    assert_eq!(text, path.to_str().unwrap());
    assert_eq!(unsafe { cnc_cdfile_td_is_available(handle, 0) }, 1);
    unsafe { cnc_cdfile_td_destroy(handle) };
}
