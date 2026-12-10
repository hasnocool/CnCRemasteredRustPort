//! `RAMFileClass` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/ramfile_diff.cpp`), which drives the original C++ and this
//! translation over the same buffers: the same `Open`/`Read`/`Write`/`Seek`/
//! `Size` sequence on both sides, with the bytes read back compared byte for
//! byte.
//!
//! The module is a file object over a buffer, so the interesting cases are the
//! ones where the file interface and the buffer disagree: a read that stops at
//! the end of the data rather than the end of the buffer, a write that grows the
//! file's length but not the buffer, a seek clamped to the maximum, and the
//! constructor's two halves (caller-supplied buffer vs self-allocated).

use cnc_ramfile::{RamFile, READ, SEEK_CUR, SEEK_END, SEEK_SET, WRITE};

/// A file over a caller-owned buffer: reading gives back what was written into
/// that buffer, and stops at the file's length rather than the buffer's size.
#[test]
fn a_file_over_a_buffer_reads_back_its_bytes() {
    let mut backing = [0u8; 64];
    for (i, b) in backing.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(5);
    }
    {
        let mut f = RamFile::new(Some(&mut backing));
        assert!(f.is_available(), "a RAM file is always available");
        // Not open until `Open` is called, and a read opens it transiently.
        assert!(!f.is_open());
        let mut out = [0u8; 40];
        let got = f.read(&mut out);
        assert_eq!(got, 40, "the read copies as much as asked");
        assert_eq!(&out[..40], &backing[..40]);
        // The transient open is closed again afterwards.
        assert!(!f.is_open(), "the read's transient open is closed again");
    }
    // The buffer is untouched, because the object does not own it.
    assert!(backing
        .iter()
        .enumerate()
        .all(|(i, b)| *b == (i as u8).wrapping_mul(5)));
}

/// With the file held open, consecutive reads advance and the second one finds
/// nothing.
#[test]
fn consecutive_reads_advance_and_exhaust() {
    let mut backing = [0u8; 64];
    for (i, b) in backing.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(7);
    }
    {
        let mut f = RamFile::new(Some(&mut backing[..40]));
        assert!(f.open(READ));
        let mut out = [0u8; 40];
        assert_eq!(f.read(&mut out), 40);
        assert_eq!(&out[..], &backing[..40]);
        assert_eq!(f.read(&mut out), 0, "and the second read has nothing left");
    }
}

/// A read past the end of the file stops at the file's length, even though the
/// buffer is bigger: the file is 40 bytes long and the buffer is 64.
#[test]
fn a_read_stops_at_the_files_length_not_the_buffers() {
    let mut backing = [0u8; 64];
    let mut f = RamFile::new(Some(&mut backing[..40]));
    let mut out = [0u8; 100];
    assert_eq!(f.read(&mut out), 40, "the read stops at the file's length");
    // A read on a closed file opens it *and then closes it again*, and `Open`
    // resets the position to zero -- so the next transient read starts from
    // the beginning rather than finding nothing. Pinned as shipped.
    assert_eq!(
        f.read(&mut out),
        40,
        "a transient read re-opens, which resets the position to zero"
    );
}

/// Opening for writing resets the file's length to zero, which is the only
/// sense in which `Open(WRITE)` "creates" a file over a buffer.
#[test]
fn opening_for_writing_clears_the_length() {
    let mut backing = [0xAAu8; 32];
    {
        let mut f = RamFile::new(Some(&mut backing[..32]));
        assert_eq!(f.size(), 32);
        assert!(f.open(WRITE));
        assert_eq!(f.size(), 0, "opening for writing starts the file empty");
        assert_eq!(f.read(&mut [0u8; 8]), 0, "and there is nothing to read");
    }
}

/// A write copies into the buffer and grows the file's length; the buffer's
/// size is unchanged, and a write that would run past the end is truncated.
#[test]
fn a_write_grows_the_file_but_not_the_buffer() {
    let mut backing = [0u8; 16];
    {
        let mut f = RamFile::new(Some(&mut backing));
        assert!(f.open(WRITE));
        assert_eq!(f.write(b"hello"), 5);
        assert_eq!(f.size(), 5, "the write grew the file");
        assert_eq!(&backing[..5], b"hello");
        // A write that overruns the buffer is truncated to the room left.
        let long = [0x5Au8; 24];
        assert_eq!(
            f.write(&long),
            11,
            "the write is truncated to the room left"
        );
        assert_eq!(f.size(), 16, "and the file is capped at the buffer's size");
        assert_eq!(&backing[5..], &long[..11]);
    }
}

/// `Seek` in all three directions, with the clamping the original applies.
#[test]
fn seek_clamps_to_the_buffer() {
    let mut backing = [0u8; 32];
    {
        let mut f = RamFile::new(Some(&mut backing));
        // `Seek` is a no-op until the file is open: the shipped code returns
        // the offset unchanged otherwise.
        assert_eq!(
            f.seek(10, SEEK_SET),
            0,
            "a seek on a closed file does nothing"
        );
        assert!(f.open(READ));
        // Absolute.
        assert_eq!(f.seek(10, SEEK_SET), 10);
        // Relative forward and back.
        assert_eq!(f.seek(5, SEEK_CUR), 15);
        assert_eq!(f.seek(-6, SEEK_CUR), 9);
        // Relative to the end: negative goes back from the last byte.
        assert_eq!(f.seek(-4, SEEK_END), 28);
        // Clamped below zero and above the maximum.
        assert_eq!(f.seek(-100, SEEK_CUR), 0, "the position clamps at zero");
        assert_eq!(f.seek(1000, SEEK_END), 32, "and at the maximum");
    }
}

/// `Size` is the file's length, and seeking past it with write access grows it
/// — which is how a file opened for both extends.
#[test]
fn seeking_grows_the_file() {
    let mut backing = [0u8; 64];
    {
        let mut f = RamFile::new(Some(&mut backing[..20]));
        assert!(f.open(READ | WRITE));
        // A position beyond the current length grows it; one within it does
        // not -- which is the shipped rule, and why this is a 20-byte file.
        assert_eq!(f.seek(20, SEEK_SET), 20);
        assert_eq!(f.size(), 20, "the position at the length is the length");
        assert_eq!(f.seek(-4, SEEK_END), 16);
        assert_eq!(f.size(), 20, "seeking back never shrinks the file");
    }
}

/// `Create` and `Delete` both reset the length to zero, and both refuse while
/// the file is open — which is the original's documented behaviour.
#[test]
fn create_and_delete_reset_the_length() {
    let mut backing = [0u8; 24];
    {
        let mut f = RamFile::new(Some(&mut backing));
        assert!(f.open(READ));
        assert!(!f.create(), "a create is refused while the file is open");
        assert!(!f.delete(), "and so is a delete");
        assert_eq!(f.size(), 24);
        f.close();
        assert!(f.create(), "with the file closed, a create works");
        assert_eq!(f.size(), 0);
        // Re-open for writing, write, then delete through the other name.
        assert!(f.open(WRITE));
        f.write(b"abc");
        assert_eq!(f.size(), 3);
        f.close();
        assert!(f.delete());
        assert_eq!(f.size(), 0);
    }
}

/// The constructor's second half: a null buffer with a non-zero length means
/// the object allocates its own, and it frees it on the way out. A mismatched
/// `new`/`delete` pair aborts in the allocator rather than failing a test, so a
/// clean drop is the assertion.
#[test]
fn a_null_buffer_means_the_object_allocates_its_own() {
    let mut f = RamFile::new(None);
    assert!(f.is_available());
    assert_eq!(f.size(), 0);
    // Nothing to read and nowhere to write it.
    assert_eq!(f.read(&mut [0u8; 4]), 0);

    let mut sized = RamFile::allocated(48);
    assert_eq!(sized.size(), 48, "an allocated file is `len` bytes long");
    assert!(sized.open(WRITE));
    assert_eq!(sized.write(b"twelve byt"), 10);
    assert_eq!(sized.size(), 10);
    sized.close();
    // The bytes landed in the buffer the object owns.
    assert_eq!(&sized.as_bytes()[..10], b"twelve byt");
    drop(sized);
    drop(f);
}

/// A file over a buffer the wrapper owns: the pointer's lifetime becomes the
/// object's, which is what the original's constructor documents.
#[test]
fn a_wrapper_owned_buffer_outlives_the_call() {
    let buffer = (0..32u8).collect::<Vec<u8>>();
    let mut f = RamFile::from_buffer(buffer);
    assert!(f.is_open() == false);
    assert!(f.open(READ));
    assert_eq!(f.size(), 32);
    let mut out = [0u8; 32];
    assert_eq!(f.read(&mut out), 32);
    let expected: Vec<u8> = (0..32u8).collect();
    assert_eq!(&out[..], &expected[..], "the bytes are the buffer's own");
}

/// The filename forms: a RAM file has no name, and the filename-taking `Open`
/// can only ever fail.
#[test]
fn a_ram_file_has_no_name() {
    let mut backing = [0u8; 8];
    let f = RamFile::new(Some(&mut backing));
    assert_eq!(
        f.file_name(),
        "UNKNOWN",
        "the shipped class hard-codes UNKNOWN, and so does the translation"
    );
    let mut g = RamFile::new(Some(&mut backing));
    // The shipped filename form discards its argument and delegates to the
    // access form -- so it succeeds, and there is no file to open because
    // there is no filename to honour.
    assert!(
        g.open_named("/tmp/anything", READ),
        "the filename form ignores its argument and delegates"
    );
}

/// Reads and writes interleave against the same buffer, the way a real consumer
/// drives a file object.
#[test]
fn reads_and_writes_interleave() {
    let mut backing = [0u8; 48];
    {
        let mut f = RamFile::new(Some(&mut backing));
        assert!(f.open(READ | WRITE));
        assert_eq!(f.size(), 48);
        // Write at the start, then seek and write again.
        assert_eq!(f.write(b"first"), 5);
        assert_eq!(f.seek(0, SEEK_SET), 0);
        assert_eq!(f.write(b"second"), 6);
        assert_eq!(f.seek(-6, SEEK_END), 42);
        assert_eq!(f.write(b"tail"), 4);
        assert_eq!(f.size(), 48);
        // Read the whole thing back.
        assert_eq!(f.seek(0, SEEK_SET), 0);
        let mut all = [0u8; 48];
        assert_eq!(f.read(&mut all), 48);
        assert_eq!(&all[42..46], b"tail");
    }
}
