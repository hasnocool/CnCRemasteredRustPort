//! `CDFileClass` from `REDALERT/CDFILE.CPP`, checked against the shipped
//! source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/cdfile_diff.cpp`.
//!
//! The static search-path state (`First`, `RawPath`, the two CD drive slots)
//! is process-wide, so the tests that touch it serialise on one mutex and call
//! `reset_state` first.

use cnc_cdfile::*;
use std::ffi::{c_char, CStr, CString};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static PATHS: Mutex<()> = Mutex::new(());

fn workdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cnc_cdfile_{}_{}_{}",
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

fn fresh() -> std::sync::MutexGuard<'static, ()> {
    let guard = PATHS.lock().unwrap_or_else(|e| e.into_inner());
    reset_state();
    reset_cd_index();
    guard
}

/// `Is_Disk_Inserted` returns true, and the DOS probe is compiled out
/// (`CDFILE.CPP:117-128`).
#[test]
fn a_disk_is_always_inserted() {
    assert!(is_disk_inserted(0));
    assert!(is_disk_inserted(25));
}

/// `CDFileClass(char const *)` stores a private copy and disables nothing
/// (`CDFILE.CPP:61-66`).
#[test]
fn the_named_constructor_takes_a_copy() {
    let _g = fresh();
    let n = cname("/tmp/cnc_cdfile_named_probe.bin");
    let mut file = unsafe { CDFile::with_name(n.as_ptr()) };
    assert_eq!(
        file.file_name().as_deref(),
        Some("/tmp/cnc_cdfile_named_probe.bin")
    );
    assert!(!file.is_open());
    assert!(!file.is_available(false));
    assert!(file.is_searching());
}

/// `CDFileClass(void)` leaves no name and no open stream
/// (`CDFILE.CPP:69-71`).
#[test]
fn the_default_constructor_has_no_name() {
    let _g = fresh();
    let mut file = CDFile::new();
    assert_eq!(file.file_name(), None);
    assert!(!file.is_open());
    assert!(!file.is_available(false));
}

/// `Set_Search_Drives` gives a path without a trailing separator one, adds it
/// to the chain, and reports found (`CDFILE.CPP:402-411, 440-441, 449-451`).
#[test]
fn a_search_path_gets_its_trailing_separator() {
    let _g = fresh();
    assert_eq!(set_search_drives("DATA"), 0);
    assert!(is_there_search_drives());
    assert_eq!(get_search_path(0).as_deref(), Some("DATA\\"));
    assert_eq!(get_search_path(1), None);
    // The unparsed list keeps the raw append (`:385-388`).
    assert_eq!(raw_path(), ";DATA");
    clear_search_drives();
    assert!(!is_there_search_drives());
}

/// A `?:` entry with no CD drive selected is ignored, and with nothing else in
/// the list the function reports "not found" (`CDFILE.CPP:420-437, 449`).
#[test]
fn a_question_mark_drive_without_a_cd_is_skipped() {
    let _g = fresh();
    assert_eq!(set_search_drives("?:\\DATA"), 1);
    assert!(!is_there_search_drives());
    assert_eq!(get_search_path(0), None);
    assert_eq!(cd_index_calls(), 0);
}

/// A `?:` entry with a selected CD and a disc answers with the drive letter and
/// adds the substituted path (`CDFILE.CPP:421-430`).
#[test]
fn a_question_mark_drive_is_filled_from_the_cd_probe() {
    let _g = fresh();
    set_cd_drive(3);
    set_cd_index_result(0);
    assert_eq!(set_search_drives("?:\\DATA"), 0);
    assert_eq!(cd_index_calls(), 1);
    assert_eq!(cd_index_drive(), 3);
    assert_eq!(cd_index_timeout(), 2 * 60);
    // `path[0] = CurrentCDDrive + 'A'` (`:428`): 3 + 'A' is 'D'.
    assert_eq!(get_search_path(0).as_deref(), Some("D:\\DATA\\"));
}

/// A selected CD whose probe says "no disc" still counts as found, but adds
/// nothing (`CDFILE.CPP:421-430`; the probe's failure is `-1`).
#[test]
fn a_selected_cd_without_a_disc_adds_nothing() {
    let _g = fresh();
    set_cd_drive(5);
    set_cd_index_result(-1);
    assert_eq!(set_search_drives("?:\\DATA"), 0);
    assert_eq!(cd_index_calls(), 1);
    assert!(!is_there_search_drives());
}

/// Multiple entries are separated at the semicolon and appended in order
/// (`CDFILE.CPP:390-448`).
#[test]
fn the_path_list_is_split_on_semicolons() {
    let _g = fresh();
    assert_eq!(set_search_drives("ONE;TWO\\"), 0);
    assert_eq!(get_search_path(0).as_deref(), Some("ONE\\"));
    assert_eq!(get_search_path(1).as_deref(), Some("TWO\\"));
    assert_eq!(get_search_path(2), None);
    assert_eq!(raw_path(), ";ONE;TWO\\");
}

/// `Set_CD_Drive` shifts the current drive into the last slot
/// (`CDFILE.CPP:513-517`).
#[test]
fn the_cd_drive_slots_shift() {
    let _g = fresh();
    set_cd_drive(3);
    assert_eq!(get_cd_drive(), 3);
    assert_eq!(get_last_cd_drive(), 0);
    set_cd_drive(7);
    assert_eq!(get_cd_drive(), 7);
    assert_eq!(get_last_cd_drive(), 3);
}

/// `Add_Search_Drive` appends to the tail of the chain (`CDFILE.CPP:469-505`).
#[test]
fn search_drives_append_to_the_tail() {
    let _g = fresh();
    add_search_drive("FIRST/");
    add_search_drive("SECOND/");
    assert_eq!(get_search_path(0).as_deref(), Some("FIRST/"));
    assert_eq!(get_search_path(1).as_deref(), Some("SECOND/"));
    assert_eq!(get_search_path(2), None);
}

/// `Clear_Search_Drives` releases the chain and reports none
/// (`CDFILE.CPP:535-560`).
#[test]
fn clearing_the_search_drives_empties_the_chain() {
    let _g = fresh();
    add_search_drive("A/");
    assert!(is_there_search_drives());
    clear_search_drives();
    assert!(!is_there_search_drives());
    assert_eq!(get_search_path(0), None);
}

/// `Set_Name` searches the path chain and keeps the resolved name
/// (`CDFILE.CPP:576-640`).
#[test]
fn set_name_finds_a_file_through_the_search_path() {
    let _g = fresh();
    let dir = workdir("search");
    let found = dir.join("found.bin");
    fs::write(&found, b"x").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("found.bin");
    let mut file = CDFile::new();
    let resolved = file.set_name(&n);
    assert!(!resolved.is_null());
    assert_eq!(file.file_name().as_deref(), found.to_str());
    assert!(file.is_available(false));
}

/// The plain name is kept when no search path holds the file
/// (`CDFILE.CPP:632-638`).
#[test]
fn an_unfound_name_falls_back_to_the_plain_spelling() {
    let _g = fresh();
    let dir = workdir("miss");
    fs::create_dir_all(&dir).unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("absent.bin");
    let mut file = CDFile::new();
    file.set_name(&n);
    assert_eq!(file.file_name().as_deref(), Some("absent.bin"));
    assert!(!file.is_available(false));
}

/// `Set_Name` with the search disabled leaves the plain name
/// (`CDFILE.CPP:580-581`).
#[test]
fn searching_disabled_skips_the_path_chain() {
    let _g = fresh();
    let dir = workdir("disabled");
    fs::write(dir.join("found.bin"), b"x").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("found.bin");
    let mut file = CDFile::new();
    file.searching(false);
    file.set_name(&n);
    assert_eq!(file.file_name().as_deref(), Some("found.bin"));
    assert!(!file.is_available(false));
}

/// `Open(filename, rights)` searches only for read (`CDFILE.CPP:650-676`).
#[test]
fn opening_for_read_goes_through_the_search_path() {
    let _g = fresh();
    let dir = workdir("openread");
    let data = dir.join("data.bin");
    fs::write(&data, b"abcdefgh").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("data.bin");
    let mut file = CDFile::new();
    assert!(file.open_named(&n, READ));
    assert!(file.is_open());
    assert_eq!(file.file_name().as_deref(), data.to_str());
    file.close();
    assert!(!file.is_open());
}

/// Opening for write does not search; the name is taken as given
/// (`CDFILE.CPP:661-663`).
#[test]
fn opening_for_write_skips_the_search_path() {
    let _g = fresh();
    let dir = workdir("openwrite");
    fs::write(dir.join("data.bin"), b"x").unwrap();
    add_search_drive(&format!("{}/", dir.to_str().unwrap()));

    let n = cname("cnc_cdfile_write_probe.bin");
    let mut file = CDFile::new();
    assert!(file.open_named(&n, WRITE));
    assert_eq!(
        file.file_name().as_deref(),
        Some("cnc_cdfile_write_probe.bin")
    );
    fs::remove_file("cnc_cdfile_write_probe.bin").unwrap();
}

/// `Open(rights)` is the base's plain open of the current name
/// (`CDFILE.CPP:182-185`).
#[test]
fn the_rights_only_open_uses_the_current_name() {
    let _g = fresh();
    let dir = workdir("openraw");
    let path = dir.join("raw.bin");
    fs::write(&path, b"12345").unwrap();
    let n = cname(path.to_str().unwrap());
    let mut file = unsafe { CDFile::with_name(n.as_ptr()) };
    assert!(file.is_available(false));
    assert!(file.open(READ));
    assert!(file.is_open());
    file.close();
}

/// The named constructor leaves the search chain and `RawPath` alone: the
/// shipped `memset(RawPath, ...)` is commented out (`CDFILE.CPP:61-66`).
#[test]
fn the_named_constructor_clears_nothing() {
    let _g = fresh();
    add_search_drive("KEEP/");
    assert_eq!(set_search_drives("RAW"), 0);
    let n = cname("x");
    let _file = unsafe { CDFile::with_name(n.as_ptr()) };
    assert!(is_there_search_drives());
    assert_eq!(get_search_path(0).as_deref(), Some("KEEP/"));
    assert_eq!(raw_path(), ";RAW");
}

/// `Refresh_Search_Drives` clears and re-parses the saved list
/// (`CDFILE.CPP:200-204`).
#[test]
fn refresh_rebuilds_the_chain_from_raw_path() {
    let _g = fresh();
    assert_eq!(set_search_drives("R1;R2"), 0);
    clear_search_drives();
    assert!(!is_there_search_drives());
    refresh_search_drives();
    assert_eq!(get_search_path(0).as_deref(), Some("R1\\"));
    assert_eq!(get_search_path(1).as_deref(), Some("R2\\"));
}

/// `Reset_Raw_Path` empties only the saved list (`CDFILE.H`'s inline member).
#[test]
fn resetting_the_raw_path_leaves_the_chain() {
    let _g = fresh();
    assert_eq!(set_search_drives("KEEP"), 0);
    assert_eq!(raw_path(), ";KEEP");
    unsafe { CDFileClass::Reset_Raw_Path() };
    assert_eq!(raw_path(), "");
    assert!(is_there_search_drives());
}

/// `Get_Search_Path` walks past the end and answers null
/// (`CDFILE.CPP:680-704`).
#[test]
fn the_search_path_index_is_bounded() {
    let _g = fresh();
    add_search_drive("ONLY/");
    assert_eq!(get_search_path(0).as_deref(), Some("ONLY/"));
    assert_eq!(get_search_path(1), None);
    assert_eq!(get_search_path(99), None);
}

/// The C-ABI wrapper reads and writes the same object.
#[test]
fn the_c_abi_copies_the_name_out() {
    let _g = fresh();
    let dir = workdir("abi");
    let path = dir.join("abi.bin");
    fs::write(&path, b"z").unwrap();
    let n = cname(path.to_str().unwrap());
    let handle = unsafe { cnc_cdfile_create_named(n.as_ptr()) };
    let mut out = [0 as c_char; 256];
    let len = unsafe { cnc_cdfile_file_name(handle, out.as_mut_ptr(), 256) };
    assert_eq!(len as usize, path.to_str().unwrap().len());
    let text = unsafe { CStr::from_ptr(out.as_ptr()) }.to_str().unwrap();
    assert_eq!(text, path.to_str().unwrap());
    assert_eq!(unsafe { cnc_cdfile_is_available(handle, 0) }, 1);
    unsafe { cnc_cdfile_destroy(handle) };
}
