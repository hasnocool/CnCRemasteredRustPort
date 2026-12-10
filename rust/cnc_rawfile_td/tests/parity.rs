//! Parity tests for `RawFileClass` against the behaviour the differential
//! harness (`cpp/harness/rawfile_td_diff.cpp`) pins on both halves. Each test
//! works on real files in a per-test scratch directory, because the module
//! *is* the disk layer: transient opens, truncation and bias windows are
//! only observable through the filesystem.

use cnc_rawfile_td::{RawFile, READ, SEEK_CUR, SEEK_END, SEEK_SET, WRITE};
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cnc_rawfile_test_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

fn seed_file(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn file_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

// 2024-02-29 13:14:16 and 2030-12-31 23:59:58, packed DOS date/time.
const DT1: u32 = ((44 << 9) | (2 << 5) | 29) << 16 | ((13 << 11) | (14 << 5) | 8);
const DT2: u32 = ((50 << 9) | (12 << 5) | 31) << 16 | ((23 << 11) | (59 << 5) | 29);

#[test]
fn a_default_object_has_no_name_and_read_rights() {
    let dir = scratch("default");
    let path = seed_file(&dir, "seed.bin", &pattern(10, 7));
    let mut f = RawFile::new();
    assert_eq!(f.file_name(), "");
    assert_eq!(f.rights(), READ);
    assert_eq!(f.bias_start(), 0);
    assert_eq!(f.bias_length(), -1);
    assert!(!f.is_open());
    assert!(!f.is_available(false));
    assert_eq!(f.set_name(None), None);
    assert_eq!(
        f.set_name(Some(path.to_str().unwrap())),
        Some(path.to_str().unwrap().to_string())
    );
    assert!(f.is_available(false));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_named_missing_file_is_unavailable_and_undeletable() {
    let dir = scratch("missing");
    let path = dir.join("missing.bin");
    let mut f = RawFile::with_name(path.to_str().unwrap());
    assert_eq!(f.rights(), 0);
    assert_eq!(f.file_name(), path.to_str().unwrap());
    assert!(!f.is_available(false));
    assert!(!f.delete());
    assert_eq!(f.get_date_time(), 0);
    assert!(!f.set_date_time(DT1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn size_sets_the_bias_length_as_a_side_effect() {
    let dir = scratch("sizebias");
    let data = pattern(100, 7);
    let path = seed_file(&dir, "seed.bin", &data);
    let mut f = RawFile::with_name(path.to_str().unwrap());
    assert!(f.is_available(false));
    assert!(f.open(READ));
    assert!(f.is_open());
    assert_eq!(f.bias_length(), -1);
    assert_eq!(f.size(), 100);
    // The shipped surprise: Size() itself installs the bias.
    assert_eq!(f.bias_length(), 100);
    let mut buf = [0u8; 10];
    assert_eq!(f.read(&mut buf), 10);
    assert_eq!(&buf, &data[..10]);
    assert_eq!(f.seek(0, SEEK_SET), 0);
    assert_eq!(f.read(&mut buf[..5]), 5);
    assert_eq!(f.seek(5, SEEK_CUR), 10);
    assert_eq!(f.seek(-2, SEEK_END), 98);
    let mut big = [0u8; 10];
    assert_eq!(f.read(&mut big), 2);
    assert_eq!(&big[..2], &data[98..]);
    assert_eq!(f.seek(1000, SEEK_SET), 100);
    assert_eq!(f.read(&mut buf[..1]), 0);
    f.close();
    assert!(!f.is_open());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_transient_write_truncates_and_grows_the_bias() {
    let dir = scratch("transient");
    let path = seed_file(&dir, "seed.bin", &pattern(20, 3));
    let mut f = RawFile::with_name(path.to_str().unwrap());
    let mut buf = [0u8; 6];
    assert_eq!(f.read(&mut buf), 6);
    assert!(!f.is_open());
    // A write on a closed file opens WRITE, which truncates.
    assert_eq!(f.write(b"XYZ"), 3);
    assert!(!f.is_open());
    assert_eq!(file_bytes(&path), b"XYZ");
    assert_eq!(f.size(), 3);
    assert_eq!(f.bias_length(), 3);
    assert_eq!(f.write(b"MORE"), 4);
    assert_eq!(f.bias_length(), 4);
    assert_eq!(f.size(), 4);
    assert_eq!(file_bytes(&path), b"MORE");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_zero_length_transient_write_still_truncates() {
    let dir = scratch("zerowrite");
    let path = seed_file(&dir, "seed.bin", &pattern(12, 5));
    let mut f = RawFile::with_name(path.to_str().unwrap());
    let mut buf = [0u8; 4];
    assert_eq!(f.read(&mut buf[..0]), 0);
    assert!(!f.is_open());
    assert_eq!(f.write(&[]), 0);
    assert!(!f.is_open());
    assert_eq!(file_bytes(&path), b"");
    assert_eq!(f.size(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn create_makes_an_empty_file_and_delete_removes_it() {
    let dir = scratch("createdelete");
    let path = dir.join("new.bin");
    let mut f = RawFile::with_name(path.to_str().unwrap());
    assert!(f.create());
    assert!(f.is_available(false));
    assert_eq!(f.size(), 0);
    assert!(f.open(WRITE));
    assert_eq!(f.write(b"hello"), 5);
    f.close();
    assert_eq!(f.size(), 5);
    assert!(f.delete());
    assert!(!f.is_available(false));
    assert!(!f.delete());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn read_write_open_creates_a_missing_file() {
    let dir = scratch("rdwr");
    let path = dir.join("fresh.bin");
    let mut f = RawFile::new();
    assert!(f.open_named(path.to_str().unwrap(), (READ | WRITE)));
    assert_eq!(f.write(b"0123456789"), 10);
    assert_eq!(f.seek(0, SEEK_SET), 0);
    let mut buf = [0u8; 10];
    assert_eq!(f.read(&mut buf), 10);
    assert_eq!(&buf, b"0123456789");
    assert_eq!(f.seek(3, SEEK_SET), 3);
    assert_eq!(f.write(b"XYZ"), 3);
    assert_eq!(f.seek(0, SEEK_END), 10);
    assert_eq!(f.write(b"!"), 1);
    f.close();
    assert_eq!(file_bytes(&path), b"012XYZ6789!");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_bias_window_moves_seeks_reads_and_writes() {
    let dir = scratch("bias");
    let data = pattern(100, 7);
    let path = seed_file(&dir, "bias.bin", &data);
    let mut f = RawFile::with_name(path.to_str().unwrap());
    assert!(f.open((READ | WRITE)));
    f.bias(10, 30);
    assert_eq!(f.bias_start(), 10);
    assert_eq!(f.bias_length(), 30);
    assert_eq!(f.size(), 30);
    assert_eq!(f.seek(0, SEEK_SET), 0);
    let mut buf = [0u8; 5];
    assert_eq!(f.read(&mut buf), 5);
    assert_eq!(&buf, &data[10..15]);
    assert_eq!(f.seek(1000, SEEK_SET), 30);
    assert_eq!(f.read(&mut buf[..1]), 0);
    assert_eq!(f.seek(-5, SEEK_CUR), 25);
    assert_eq!(f.write(b"QQ"), 2);
    assert_eq!(f.seek(30, SEEK_SET), 30);
    assert_eq!(f.write(b"ZZZZZ"), 5);
    // Writing past the window end grows the bias length.
    assert_eq!(f.bias_length(), 35);
    assert_eq!(f.size(), 35);
    f.bias(0, -1);
    assert_eq!(f.bias_length(), -1);
    assert_eq!(f.size(), 100);
    f.close();
    let mut expect = data.clone();
    expect[35] = b'Q';
    expect[36] = b'Q';
    expect[40..45].copy_from_slice(b"ZZZZZ");
    assert_eq!(file_bytes(&path), expect);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn date_time_round_trips_and_obeys_the_rights_check() {
    let dir = scratch("dates");
    let path = seed_file(&dir, "dates.bin", &pattern(16, 9));
    let mut f = RawFile::with_name(path.to_str().unwrap());
    // Open READ|WRITE: the shipped Rights==READ check refuses the stamp.
    assert!(f.open((READ | WRITE)));
    assert!(!f.set_date_time(DT1));
    f.close();
    // Closed: opens READ, stamps, closes.
    assert!(f.set_date_time(DT1));
    assert_eq!(f.get_date_time(), DT1);
    assert!(f.open(READ));
    assert_eq!(f.get_date_time(), DT1);
    assert!(f.set_date_time(DT2));
    assert_eq!(f.get_date_time(), DT2);
    f.close();
    // Open WRITE: refused again. (The WRITE open itself truncates the
    // file, which restamps its mtime to now -- so DT2 is gone.)
    assert!(f.open(WRITE));
    assert!(!f.set_date_time(DT1));
    f.close();
    assert_ne!(f.get_date_time(), DT2);
    assert_ne!(f.get_date_time(), DT1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn set_name_switches_and_clears_the_associated_file() {
    let dir = scratch("setname");
    let a = seed_file(&dir, "a.bin", &pattern(8, 11));
    let b = seed_file(&dir, "b.bin", &pattern(8, 13));
    let mut f = RawFile::with_name(a.to_str().unwrap());
    assert_eq!(
        f.set_name(Some(b.to_str().unwrap())),
        Some(b.to_str().unwrap().to_string())
    );
    assert_eq!(f.file_name(), b.to_str().unwrap());
    assert_eq!(f.set_name(None), None);
    assert_eq!(f.file_name(), "");
    assert!(!f.is_available(false));
    assert_eq!(
        f.set_name(Some(a.to_str().unwrap())),
        Some(a.to_str().unwrap().to_string())
    );
    assert!(f.open(READ));
    let mut buf = [0u8; 3];
    assert_eq!(f.read(&mut buf), 3);
    assert_eq!(&buf, &pattern(8, 11)[..3]);
    f.close();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_empty_file_sizes_to_zero_and_reads_nothing() {
    let dir = scratch("empty");
    let path = seed_file(&dir, "empty.bin", &[]);
    let mut f = RawFile::with_name(path.to_str().unwrap());
    assert!(f.is_available(false));
    assert!(f.open(READ));
    assert_eq!(f.size(), 0);
    let mut buf = [0u8; 5];
    assert_eq!(f.read(&mut buf), 0);
    assert_eq!(f.seek(0, SEEK_END), 0);
    f.close();
    let _ = std::fs::remove_dir_all(&dir);
}
