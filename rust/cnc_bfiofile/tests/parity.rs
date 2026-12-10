//! `BufferIOFileClass` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/bfiofile_diff.cpp`), which drives the original C++ and this
//! translation over copies of the same file: the same
//! `Open`/`Read`/`Write`/`Seek`/`Cache`/`Commit`/`Close` sequence on both sides,
//! with every return value and every byte compared.
//!
//! The interesting cases are the ones where the buffer and the disk disagree,
//! because that is where a translation of one and not the other shows up: a read
//! served from the cache does not move the file, a write that lands in the buffer
//! reaches disk only on `Commit`, and a seek inside the buffer does not disturb
//! the file position.
//!
//! Several of the expectations below look wrong until they are read against
//! `BFIOFILE.CPP`, and that is the point of pinning them: the file object is
//! written against the DOS file API, and three of its behaviours are
//! consequences of that rather than of this translation.

use cnc_bfiofile::{BufferedFile, READ, SEEK_CUR, SEEK_END, SEEK_SET, WRITE};

/// A scratch file with the same bytes in it on both sides of a comparison.
fn scratch(dir: &std::path::Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("write the scratch file");
    path
}

/// A fresh temporary directory for one test.
fn workspace(tag: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("cnc_bfiofile_test_{}_{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// A file object over a real file: the name round-trips, an un-opened read
/// opens, reads and closes, and `Size` is the file's length.
#[test]
fn a_file_object_reads_the_bytes_on_disk() {
    let dir = workspace("reads");
    let path = scratch(&dir, "data.bin", b"the quick brown fox");
    let name = path.to_str().unwrap();
    let mut f = BufferedFile::with_name(name);
    assert_eq!(f.file_name(), name, "the name round-trips through Set_Name");
    assert!(f.is_available(), "the file exists, so it is available");
    assert!(!f.is_open(), "and it is not open until Open is called");

    let mut out = [0u8; 19];
    assert_eq!(f.read(&mut out), 19);
    assert_eq!(&out[..19], b"the quick brown fox");
    assert_eq!(f.size(), 19, "and Size is the file's length");
    // The read left the file open: `Read` opens it and only closes it again when
    // it was the one that opened it, and here it was.
    assert!(!f.is_open(), "the read's transient open is closed again");

    let _ = std::fs::remove_dir_all(&dir);
}

/// `Cache` brings the file into RAM and reads are then served from the buffer.
/// A write with the object *held* open for reading is refused -- the shipped
/// `Error(EACCES)` path -- but a write on a closed object opens itself, so the
/// order of these two calls decides the answer.
#[test]
fn caching_reads_through_the_buffer() {
    let dir = workspace("cache");
    let path = scratch(&dir, "data.bin", b"0123456789");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    // A zero size means "the file's own size", so the whole file is cached.
    assert!(f.cache(0), "a zero-size cache is the file's own size");
    // Cache opens the raw file to fill the buffer and closes it again, and it
    // never sets the object's open flag -- so `Is_Open` is false. Pinned as
    // shipped, because it looks like a bug and is not.
    assert!(
        !f.is_open(),
        "Cache fills the buffer without leaving the file open"
    );

    // Holding it open for reading: a read resets the buffer position, so the
    // whole cached file comes back.
    assert!(f.open(READ));
    let mut out = [0u8; 10];
    assert_eq!(f.read(&mut out), 10);
    assert_eq!(&out[..10], b"0123456789");
    assert_eq!(f.size(), 10, "and the cached length is the file's length");
    assert!(f.is_open());

    // Held open for reading, a write is refused: the shipped code falls through
    // to `Error(EACCES)` and writes nothing.
    assert_eq!(
        f.write(b"ABCD"),
        0,
        "an object held open for reading refuses a write"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"0123456789",
        "so the disk copy is untouched"
    );

    // Closing with nothing changed commits nothing either.
    f.close();
    assert_eq!(std::fs::read(&path).unwrap(), b"0123456789");

    // But the same write on a *closed* object succeeds, because `Write` opens
    // the object itself -- for writing. That open truncates the file and the
    // write's own `Close` commits the changed region, so the file becomes the
    // four written bytes.
    assert_eq!(f.write(b"ABCD"), 4, "a closed object's write opens itself");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"ABCD",
        "which truncates and commits on the way out"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// The write path, and the order it demands: the object must be cached *before*
/// it is opened for writing. Opening for writing through the buffer truncates
/// the file and marks the disk open, and only then does a write have somewhere
/// to commit to. With the order reversed the write still reports success, but
/// nothing lands until a `Close` that has a disk open to commit to.
#[test]
fn caching_then_opening_for_writing() {
    let dir = workspace("write");
    let path = scratch(&dir, "data.bin", b"0123456789");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    // The cache first: it fills the buffer from the file and closes the file
    // again, leaving the object unopened.
    assert!(f.cache(0));
    assert!(!f.is_open(), "a cache leaves the object unopened");

    // Now opened for writing: the file is truncated (the shipped create mode
    // and POSIX `"wb"` both do) and the disk is marked open.
    assert!(f.open(WRITE));
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"",
        "opening for writing through a buffer truncates"
    );
    assert!(f.is_open());

    // The write lands in the buffer and grows the file's length.
    assert_eq!(f.write(b"ABCD"), 4);
    assert_eq!(f.size(), 4, "and the length grew with it");
    // Nothing has reached disk yet: the buffer holds the change and `Commit`
    // has not run.
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"",
        "the change is still only in the buffer"
    );

    // `Close` commits, and the changed region lands. `Commit` writes exactly
    // `BufferChangeEnd - BufferChangeBeg` bytes at
    // `TrueFileStart + BufferFilePos + BufferChangeBeg`, so the four bytes land
    // at the start.
    f.close();
    assert_eq!(std::fs::read(&path).unwrap(), b"ABCD");
    assert!(!f.is_open(), "and the object is closed afterwards");

    let _ = std::fs::remove_dir_all(&dir);
}

/// Without a buffer, every operation is the raw file's: a read moves the
/// position, a write lands on disk at once, and a seek is the file's own.
#[test]
fn without_a_buffer_every_operation_is_the_raw_file() {
    let dir = workspace("raw");
    let path = scratch(&dir, "data.bin", b"0123456789");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(f.open(READ));
    let mut out = [0u8; 5];
    assert_eq!(f.read(&mut out), 5);
    assert_eq!(&out[..5], b"01234", "a raw read moves the file position");
    assert_eq!(f.read(&mut out), 5);
    assert_eq!(&out[..5], b"56789");
    assert_eq!(f.seek(2, SEEK_SET), 2);
    assert_eq!(f.read(&mut out), 5);
    assert_eq!(&out[..5], b"23456");
    f.close();
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"0123456789",
        "a read leaves the file alone"
    );

    // A raw write lands at once -- the shipped DOS write is unbuffered, and the
    // stub flushes so the same is true here.
    let mut g = BufferedFile::with_name(name);
    assert!(g.open(WRITE));
    assert_eq!(g.write(b"XY"), 2);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"XY",
        "with no buffer, the write goes straight to disk, over a file the open had truncated"
    );
    g.close();

    let _ = std::fs::remove_dir_all(&dir);
}

/// `Create`, `Delete` and `Is_Available` over a real path.
#[test]
fn create_and_delete_a_real_file() {
    let dir = workspace("createdelete");
    let path = dir.join("made.bin");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(!f.is_available(), "nothing exists yet");
    assert!(f.create(), "Create makes an empty file");
    assert!(f.is_available(), "and now it is available");
    assert_eq!(f.size(), 0);

    let mut g = BufferedFile::with_name(name);
    assert!(g.delete(), "Delete removes it");
    assert!(!g.is_available(), "and it is gone again");
    // Deleting an absent file is not a legal no-op: the shipped `Delete` first
    // checks `Is_Available`, and a file that is not there returns false.
    assert!(!f.delete(), "and a second delete of a missing file says so");
    assert!(!f.is_available());

    let _ = std::fs::remove_dir_all(&dir);
}

/// `Seek` from the end, and the clamping the shipped code applies.
#[test]
fn seek_from_the_end_and_the_raw_clamps() {
    let dir = workspace("seek");
    let path = scratch(&dir, "data.bin", b"0123456789");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(f.open(READ));
    assert_eq!(f.seek(2, SEEK_SET), 2);
    assert_eq!(f.seek(3, SEEK_CUR), 5);
    assert_eq!(f.seek(-2, SEEK_END), 8);
    // Past the end, the position is where it was asked and the read is short.
    assert_eq!(f.seek(100, SEEK_SET), 100);
    let mut out = [0u8; 8];
    assert_eq!(f.read(&mut out), 0, "a read past the end reads nothing");
    f.close();

    let _ = std::fs::remove_dir_all(&dir);
}

/// The shipped surprise: `Is_Available` is unconditionally true while a buffer
/// is in use, because the object reports itself available before anything has
/// been read from disk.
#[test]
fn a_buffered_object_is_always_available() {
    let dir = workspace("always");
    let path = dir.join("missing.bin");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(
        !f.is_available(),
        "without a buffer, a missing file is not available"
    );
    // `Cache` on a missing file: `FileSize` is zero, so with no size given the
    // call asks for a zero-byte buffer and fails. With a size, it succeeds...
    assert!(!f.cache(0), "a cache of a missing file with no size fails");
    assert!(f.cache(2048), "a sized cache of a missing file succeeds");
    assert!(
        f.is_available(),
        "and now the object reports itself available -- the shipped behaviour"
    );
    assert_eq!(f.size(), 0, "and the file is empty");

    let _ = std::fs::remove_dir_all(&dir);
}

/// A mismatched `new`/`delete` pair aborts in the allocator rather than failing
/// a test, so a clean drop of a self-allocated buffer is the assertion.
#[test]
fn the_cache_frees_what_it_allocated() {
    let dir = workspace("free");
    let path = scratch(&dir, "data.bin", b"abcd");
    let name = path.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(f.cache(0), "the cache allocates its own buffer");
    assert_eq!(f.size(), 4);
    f.free();
    // After `Free` the buffer is gone, so a read with no buffer reaches the
    // raw file again.
    let mut out = [0u8; 4];
    assert_eq!(
        f.read(&mut out),
        4,
        "a read with no buffer reaches the file"
    );
    assert_eq!(&out[..4], b"abcd");
    // And dropping the object frees the cache it still owns.
    drop(f);

    let _ = std::fs::remove_dir_all(&dir);
}

/// `Set_Name` on an object with a buffer commits first. The commit writes only
/// the changed region, over a file that the writing `Open` had truncated -- so
/// what lands on the old file is the changed region and nothing else.
#[test]
fn set_name_commits_what_it_had() {
    let dir = workspace("setname");
    let path = scratch(&dir, "a.bin", b"aaaa");
    let other = dir.join("b.bin");
    let name = path.to_str().unwrap();
    let other_name = other.to_str().unwrap();

    let mut f = BufferedFile::with_name(name);
    assert!(f.cache(0));
    assert_eq!(f.write(b"bb"), 2, "the write lands in the buffer");
    // The write opened the object for writing, which truncated the file, and
    // committed the changed two bytes -- so the old file holds "bb".
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"bb",
        "and the old file has the buffered write, over a truncated file"
    );

    let got = f.set_name(other_name);
    assert_eq!(got, other_name, "Set_Name returns the new name");
    // Nothing has changed since the commit, so the second one writes nothing.
    assert_eq!(std::fs::read(&path).unwrap(), b"bb");

    let _ = std::fs::remove_dir_all(&dir);
}
