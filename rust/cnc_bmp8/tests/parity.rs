//! `BMP8` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/bmp8_diff.cpp`), which drives the original C++ and this
//! translation over the same file: the same `Init`, then every field of the
//! header it built, every byte of the palette it built, and every read it made,
//! compared.
//!
//! The interesting coverage is what the module does with the bytes between the
//! four `ReadFile` calls, because that is all it does: it copies twelve fields
//! out of the info header, it turns a 1024-byte colour table into a 256-entry
//! `LOGPALETTE`, and it allocates a pixel buffer of `bfSize - bfOffBits` bytes.
//!
//! Two of the expectations below look wrong until they are read against
//! `BMP8.CPP`, and both are the shipped behaviour rather than this
//! translation's:

use cnc_bmp8::{reset_recorder, Bmp8};

/// The recorder is a process-wide pair of globals, exactly as the C++ side's
/// are, so tests that read it after a load cannot run in parallel with each
/// other. The same three crates that guard a process-wide static do it this way.
fn recorder() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A 2x2, 8-bit BMP: a 14-byte file header, a 40-byte info header, a 256-entry
/// colour table and four pixel bytes.
fn write_tiny(path: &std::path::Path) {
    // A deterministic colour table: entry i is (i, i*3, i*7, 0).
    let mut pal = Vec::with_capacity(1024);
    for i in 0..256u32 {
        pal.push((i & 0xFF) as u8);
        pal.push(((i * 3) & 0xFF) as u8);
        pal.push(((i * 7) & 0xFF) as u8);
        pal.push(0);
    }
    let pixels: [u8; 4] = [0, 1, 2, 3];
    let off_bits = 14 + 40 + 1024;
    let mut buf = Vec::new();
    buf.extend_from_slice(b"BM");
    buf.extend_from_slice(&((off_bits + pixels.len()) as u32).to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&(off_bits as u32).to_le_bytes());
    buf.extend_from_slice(&40u32.to_le_bytes()); // biSize
    buf.extend_from_slice(&2i32.to_le_bytes()); // biWidth
    buf.extend_from_slice(&2i32.to_le_bytes()); // biHeight
    buf.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    buf.extend_from_slice(&8u16.to_le_bytes()); // biBitCount
    buf.extend_from_slice(&0u32.to_le_bytes()); // biCompression
    buf.extend_from_slice(&(pixels.len() as u32).to_le_bytes()); // biSizeImage
    buf.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    buf.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    buf.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    buf.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant
    assert_eq!(buf.len(), 14 + 40);
    buf.extend_from_slice(&pal);
    buf.extend_from_slice(&pixels);
    std::fs::write(path, &buf).expect("write the test bitmap");
}

/// `Init` reads four blocks in order: the file header, the info header, the
/// colour table and the pixels. Those four reads, with their counts, are the
/// module's whole I/O behaviour and they are what the harness compares.
#[test]
fn init_reads_the_four_blocks_in_order() {
    let dir = std::env::temp_dir().join("cnc_bmp8_reads");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tiny.bmp");
    write_tiny(&path);
    let name = path.to_str().unwrap();

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(bmp.init(name), "the loader reports success");

    let reads = bmp.reads();
    assert_eq!(reads.len(), 4, "four reads, in the shipped order");
    // The file header, then the info header, then the colour table, then the
    // pixels. The colour table's request is `1 << biBitCount` entries of four
    // bytes -- the module spells it that way, not as a 1024 it knew about.
    assert_eq!(reads[0].requested, 14, "the BITMAPFILEHEADER");
    assert_eq!(reads[0].count, 14);
    assert_eq!(&reads[0].bytes[..2], b"BM", "and it is a BMP");
    assert_eq!(reads[1].requested, 40, "the BITMAPINFOHEADER");
    assert_eq!(reads[1].count, 40);
    assert_eq!(
        reads[2].requested, 1024,
        "the colour table, as 1<<8 entries of RGBQUAD"
    );
    assert_eq!(reads[2].count, 1024);
    assert_eq!(
        reads[3].requested, 4,
        "the pixels, as bfSize - bfOffBits -- which for this file is 4"
    );
    assert_eq!(reads[3].count, 4);
    assert_eq!(
        &reads[3].bytes[..4],
        &[0, 1, 2, 3],
        "and they are the file's own"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// The header the module built for `CreateDIBitmap`: twelve fields copied out of
/// the info header it read. Nothing here is interpreted -- it is the shipped
/// copy, field for field.
#[test]
fn init_builds_the_dib_header_from_the_info_header() {
    let dir = std::env::temp_dir().join("cnc_bmp8_header");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tiny.bmp");
    write_tiny(&path);
    let name = path.to_str().unwrap();

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(bmp.init(name));
    let h = bmp.dib_header().expect("the module reached CreateDIBitmap");
    assert_eq!(h.size, 40, "biSize, copied verbatim");
    assert_eq!(h.width, 2);
    assert_eq!(h.height, 2);
    assert_eq!(h.planes, 1);
    assert_eq!(h.bit_count, 8);
    assert_eq!(h.compression, 0);
    assert_eq!(h.size_image, 4);
    assert_eq!(h.clr_used, 0);

    let _ = std::fs::remove_dir_all(&dir);
}

/// The palette the module built from the colour table: 256 entries, a version of
/// `0x300`, and the shipped transform, which assigns the colour table's **first**
/// byte -- whose `RGBQUAD` field is `rgbBlue` -- to `peRed` and the third to
/// `peBlue`. So the palette's red and blue are swapped relative to the file.
///
/// This is the shipped behaviour, both halves do it, and a translation that
/// "fixed" it would fail the differential.
#[test]
fn init_builds_the_palette_with_the_shipped_channel_order() {
    let dir = std::env::temp_dir().join("cnc_bmp8_palette");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tiny.bmp");
    write_tiny(&path);
    let name = path.to_str().unwrap();

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(bmp.init(name));
    let p = bmp.palette().expect("the module reached CreatePalette");
    assert_eq!(p.version, 0x0300, "palVersion is the shipped 0x300");
    assert_eq!(p.entries, 256, "palNumEntries is the shipped 256");

    // Entry i of the colour table is (i, i*3, i*7, 0) in `RGBQUAD` order --
    // that is, `rgbBlue = i`, `rgbGreen = i*3`, `rgbRed = i*7`, `rgbReserved =
    // 0`. The module's `palPalEntry[i]` reads those four bytes in order and
    // names them peRed, peGreen, peBlue, peFlags.
    for i in 0..256usize {
        let e = p.colors[i];
        let expected_red = (i & 0xFF) as u8;
        let expected_green = ((i * 3) & 0xFF) as u8;
        let expected_blue = ((i * 7) & 0xFF) as u8;
        assert_eq!(
            e,
            [expected_red, expected_green, expected_blue, 0],
            "entry {} is the colour table's four bytes, in its order",
            i
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// A file that is not a BMP: the module reads the header, then reads the info
/// header, and `CreateDIBitmap` is still reached with whatever it copied -- the
/// shipped loader does not validate `biBitCount` or `biCompression`, so a
/// truncated or wrong-kind file is read as far as the bytes allow.
#[test]
fn a_missing_file_fails_at_the_open() {
    let dir = std::env::temp_dir().join("cnc_bmp8_missing");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let name = dir.join("nope.bmp");

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(
        !bmp.init(name.to_str().unwrap()),
        "a missing file fails at CreateFile, as the shipped `!hFile` check does"
    );
    assert!(bmp.dib_header().is_none(), "so nothing was built");
    assert!(bmp.palette().is_none());
    assert_eq!(bmp.reads().len(), 0, "and nothing was read");

    let _ = std::fs::remove_dir_all(&dir);
}

/// A short file: the module asks for the full block, gets less, and copies what
/// it got. `ReadFile`'s reported count is what the shipped code would have seen,
/// and the loader still reaches `CreateDIBitmap`.
#[test]
fn a_short_file_reads_what_is_there() {
    let dir = std::env::temp_dir().join("cnc_bmp8_short");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("short.bmp");
    // A file header and nothing else.
    let mut buf = Vec::new();
    buf.extend_from_slice(b"BM");
    buf.extend_from_slice(&1082u32.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&1078u32.to_le_bytes());
    std::fs::write(&path, &buf).unwrap();
    let name = path.to_str().unwrap();

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(
        bmp.init(name),
        "the loader reports success: it has no failure path here"
    );
    let reads = bmp.reads();
    assert_eq!(reads.len(), 4, "four reads, as before");
    assert_eq!(reads[0].count, 14, "the header is present");
    assert_eq!(reads[1].count, 0, "and the info header is not");
    assert_eq!(reads[2].count, 0, "so the colour table is not either");
    // The pixel block asks for `bfSize - bfOffBits`. This file's `bfSize` is
    // 1082 and its `bfOffBits` 1078, so it asks for 4 -- and reads none of them,
    // because only the file header is present.
    assert_eq!(reads[3].requested, 4);
    assert_eq!(reads[3].count, 0, "and reads none of it");

    let _ = std::fs::remove_dir_all(&dir);
}

/// Dropping the object after a successful load is a clean no-op: the stub's
/// `DeleteObject` succeeds, and the buffers the module allocated are released by
/// the module's own `delete[]` inside `Init`.
#[test]
fn a_drop_after_a_load_is_clean() {
    let dir = std::env::temp_dir().join("cnc_bmp8_drop");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tiny.bmp");
    write_tiny(&path);
    let name = path.to_str().unwrap();

    let _lock = recorder();
    reset_recorder();
    let mut bmp = Bmp8::new();
    assert!(bmp.init(name));
    drop(bmp);

    // And again: the process must survive the `delete[]` shaped free, which is
    // the assertion -- a mismatched pair aborts in the allocator rather than
    // failing a test.
    let mut again = Bmp8::new();
    assert!(again.init(name));
    drop(again);

    let _ = std::fs::remove_dir_all(&dir);
}
