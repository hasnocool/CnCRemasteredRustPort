//! Keyframe interpolation from `REDALERT/2KEYFRAM.CPP`, checked against the
//! shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the differential harness (`cpp/harness/2keyfram_diff.cpp`) runs the real
//! shipped `Build_Frame` and the translation on the same blocks, and the values
//! pinned below are the ones that harness measured. The four that a first
//! reading is likely to get wrong:
//!
//! * the frame table is **four-byte** entries, because the Win32 `unsigned long`
//!   is four bytes; an eight-byte table puts frame 1's entry inside frame 0's
//!   LCW stream;
//! * `Build_Frame` answers 0 for `framenumber == frames`, not only for greater;
//! * a `KF_KEYDELTA` frame applies exactly one XOR delta and leaves
//!   `Get_Last_Frame_Length` at 0;
//! * a two-delta `KF_DELTA` target answers `key ^ d2 ^ d1` — one application of
//!   each — not a double application of the target delta.

use cnc_2keyfram::*;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The unit has process-wide cache state; serialise the tests that touch it.
fn lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
}

const KF_KEYFRAME: u8 = 0x80;
const KF_KEYDELTA: u8 = 0x40;
const KF_DELTA: u8 = 0x20;

fn w16(b: &mut [u8], at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn w24(b: &mut [u8], at: usize, v: u32) {
    b[at] = v as u8;
    b[at + 1] = (v >> 8) as u8;
    b[at + 2] = (v >> 16) as u8;
}

fn entry_at(frame: usize) -> usize {
    14 + 8 * frame
}

fn header(frames: usize, width: u16, height: u16, flags: u16) -> Vec<u8> {
    let mut b = vec![0u8; entry_at(frames)];
    w16(&mut b, 0, frames as u16);
    w16(&mut b, 6, width);
    w16(&mut b, 8, height);
    w16(&mut b, 12, flags);
    b
}

fn append(b: &mut Vec<u8>, stream: &[u8]) -> usize {
    let at = b.len();
    b.extend_from_slice(stream);
    at
}

fn lcw_literals(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in raw.chunks(63) {
        out.push(0x80 | chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
    out.push(0x80);
    out
}

fn xor_dump(count: u8, value: u8) -> Vec<u8> {
    let mut out = vec![count];
    out.resize(1 + count as usize, value);
    out.extend_from_slice(&[0x80, 0, 0]);
    out
}

fn xor_run(count: u8, value: u8) -> Vec<u8> {
    vec![0, count, value, 0x80, 0, 0]
}

fn build(block: &[u8], frame: u16, size: usize) -> (u32, usize, Vec<u8>) {
    set_use_big_shape_buffer(false);
    let mut out = vec![0xAAu8; size];
    let ret = unsafe { build_frame_slice(block, frame, &mut out) };
    (ret, last_frame_length() as usize, out)
}

#[test]
fn the_header_is_fourteen_bytes_and_the_frame_table_is_four_byte_entries() {
    let _guard = lock();
    let raw0 = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    let raw1 = [11u8, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
    let mut block = header(2, 4, 3, 0);
    let off0 = append(&mut block, &lcw_literals(&raw0));
    let off1 = append(&mut block, &lcw_literals(&raw1));
    w24(&mut block, entry_at(0), off0 as u32);
    block[entry_at(0) + 3] = KF_KEYFRAME;
    w24(&mut block, entry_at(1), off1 as u32);
    block[entry_at(1) + 3] = KF_KEYFRAME;

    // Measured: entry 1 begins at byte 22. An eight-byte entry would begin at
    // 30, inside key 0's stream, and frame 1 would not answer raw1.
    assert_eq!(entry_at(1), 22);
    let (_, len0, out0) = build(&block, 0, 12);
    assert_eq!(out0, raw0);
    assert_eq!(len0, 0);
    let (_, len1, out1) = build(&block, 1, 12);
    assert_eq!(out1, raw1);
    assert_eq!(len1, 0);

    unsafe {
        assert_eq!(frame_count(block.as_ptr().cast()), 2);
        assert_eq!(frame_width(block.as_ptr().cast()), 4);
        assert_eq!(frame_height(block.as_ptr().cast()), 3);
        assert_eq!(frame_x(block.as_ptr().cast()), 0);
        assert_eq!(frame_y(block.as_ptr().cast()), 0);
    }
}

#[test]
fn a_frame_number_equal_to_the_count_is_invalid_and_leaves_the_buffer_alone() {
    let _guard = lock();
    let mut block = header(1, 4, 3, 0);
    let off = append(&mut block, &lcw_literals(&[1u8; 12]));
    w24(&mut block, entry_at(0), off as u32);
    block[entry_at(0) + 3] = KF_KEYFRAME;

    let (ret, _, out) = build(&block, 1, 12);
    assert_eq!(ret, 0, "framenumber == frames answers 0");
    assert_eq!(out, vec![0xAAu8; 12]);
    let (ret, _, out) = build(&block, 65535, 12);
    assert_eq!(ret, 0);
    assert_eq!(out, vec![0xAAu8; 12]);
}

#[test]
fn a_key_delta_applies_one_xor_delta_and_leaves_length_zero() {
    let _guard = lock();
    let raw = [
        0x10u8, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0,
    ];
    let mut block = header(1, 4, 3, 0);
    let key = append(&mut block, &lcw_literals(&raw));
    let delta = append(&mut block, &xor_dump(4, 0xFF));
    w24(&mut block, entry_at(0), delta as u32);
    block[entry_at(0) + 3] = KF_KEYDELTA;
    w24(&mut block, entry_at(0) + 4, key as u32);

    let (_, len, out) = build(&block, 0, 12);
    let mut want = raw.to_vec();
    for b in want.iter_mut().take(4) {
        *b ^= 0xFF;
    }
    assert_eq!(out, want);
    assert_eq!(len, 0);
}

#[test]
fn a_two_delta_target_applies_each_delta_once() {
    let _guard = lock();
    let raw = [0x80u8, 0, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let mut block = header(3, 4, 3, 0);
    let key = append(&mut block, &lcw_literals(&raw));
    let d1 = append(&mut block, &xor_run(4, 0x55));
    let d2 = append(&mut block, &xor_dump(2, 0x0F));

    // Base frame 0: the key stream and the key offset.
    w24(&mut block, entry_at(0), key as u32);
    block[entry_at(0) + 3] = KF_KEYFRAME;
    w24(&mut block, entry_at(0) + 4, key as u32);

    // Frame 1's first word is the base entry's offsets[2]; frame 2's is
    // offsets[4]. The delta replay reads them from there.
    w24(&mut block, entry_at(1), d1 as u32);
    block[entry_at(1) + 3] = KF_DELTA;
    w24(&mut block, entry_at(1) + 4, 0);
    w24(&mut block, entry_at(2), d2 as u32);
    block[entry_at(2) + 3] = KF_DELTA;
    w24(&mut block, entry_at(2) + 4, 0);

    // Measured off the shipped function: d2 applies once and d1 applies once.
    // The first two bytes carry both; the next two only d1's run.
    let (_, len, out) = build(&block, 2, 12);
    let mut want = raw.to_vec();
    for b in want.iter_mut().take(2) {
        *b ^= 0x0F;
    }
    for b in want.iter_mut().take(4) {
        *b ^= 0x55;
    }
    assert_eq!(out, want);
    assert_eq!(len, 0);
}

#[test]
fn null_inputs_answer_zero_and_a_palette_lands_at_the_shipped_offset() {
    let _guard = lock();
    set_use_big_shape_buffer(false);
    let mut out = [0xAAu8; 12];
    unsafe {
        assert_eq!(build_frame(std::ptr::null(), 0, out.as_mut_ptr().cast()), 0);
        assert_eq!(build_frame(out.as_ptr().cast(), 0, std::ptr::null_mut()), 0);
        assert_eq!(frame_count(std::ptr::null()), 0);
    }

    // (4 << 1) * frames + 16 + sizeof(header) = 8 + 16 + 14 = 38 for one frame.
    let mut block = vec![0u8; 14 + 8 + 16 + 768];
    w16(&mut block, 0, 1);
    w16(&mut block, 12, 1);
    for (i, b) in block[38..38 + 768].iter_mut().enumerate() {
        *b = (i * 7) as u8;
    }
    let mut palette = vec![0u8; 768];
    unsafe {
        assert!(frame_palette(
            block.as_ptr().cast(),
            palette.as_mut_ptr().cast()
        ));
    }
    assert_eq!(palette[0], 0);
    assert_eq!(palette[5], 5 * 7);
    assert_eq!(palette[767], (767 * 7) as u8);
}

#[test]
fn the_cache_flag_round_trips_through_the_shipped_switches() {
    let _guard = lock();
    check_use_compressed_shapes();
    assert!(use_big_shape_buffer());
    disable_uncompressed_shapes();
    assert!(!use_big_shape_buffer());
    enable_uncompressed_shapes();
    assert!(use_big_shape_buffer());
    disable_uncompressed_shapes();
    assert!(!use_big_shape_buffer());
}
