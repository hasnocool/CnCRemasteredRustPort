use cnc_lcw::uncompress;

// The two "copy from destination" opcodes use different offset origins, which is
// the easiest thing to get wrong when changing this code:
//   * medium/long copy: offset from the START of the destination buffer
//   * short copy:       offset back from the CURRENT write position
const ALL_OPCODES_PACKED: &[u8] = &[
    0x84, 100, 101, 102, 103, // literal run of 4
    0xC3, 0x01, 0x00, // medium copy from dest: 6 bytes from offset 1
    0xFF, 0x05, 0x00, 0x01, 0x00, // long copy from dest: 5 bytes from offset 1
    0xFE, 0x0A, 0x00, 0x77, // long run: 10 bytes of 0x77
    0x30, 0x0C, // short copy from dest: 6 bytes, 12 back
    0x80, // end of data
];

const ALL_OPCODES_EXPECTED: &[u8] = &[
    100, 101, 102, 103, 101, 102, 103, 101, 102, 103, 101, 102, 103, 101, 102, 119, 119, 119, 119,
    119, 119, 119, 119, 119, 119, 101, 102, 119, 119, 119, 119,
];

/// Decompresses into a buffer with `slack` spare bytes, as the long-run opcode
/// can write past the logical end.
fn run(packed: &[u8], expected_len: usize, slack: usize) -> Vec<u8> {
    let mut out = vec![0u8; expected_len + slack];
    let written = uncompress(packed, &mut out);
    assert_eq!(written, expected_len, "returned length");
    out.truncate(written);
    out
}

#[test]
fn every_opcode_once() {
    assert_eq!(
        run(ALL_OPCODES_PACKED, ALL_OPCODES_EXPECTED.len(), 64),
        ALL_OPCODES_EXPECTED
    );
}

#[test]
fn bytes_after_the_end_marker_are_ignored() {
    let mut packed = ALL_OPCODES_PACKED.to_vec();
    packed.extend_from_slice(b"JUNK");
    assert_eq!(
        run(&packed, ALL_OPCODES_EXPECTED.len(), 64),
        ALL_OPCODES_EXPECTED
    );
}

#[test]
fn run_opcode_alignment_paths() {
    // The long-run branch aligns the destination with
    // `dest_ptr + 4 - (dest_ptr & 3)` and then fills in word pairs. Writing the
    // same packet at four different destination alignments must produce the same
    // bytes, which is what the address arithmetic is for.
    let packed = [0xFE, 100, 0x00, 0x5A, 0x80];
    let expected = [0x5A; 100];
    for align in 0..4usize {
        let mut out = vec![0u8; 100 + align + 64];
        let written = uncompress(&packed, &mut out[align..]);
        assert_eq!(written, 100, "align {align}");
        assert_eq!(&out[align..align + 100], &expected, "align {align}");
    }
}

#[test]
fn odd_run_length() {
    // 129 bytes: the aligned fill, the word-doubling loop and the odd tail all
    // have work to do.
    let packed = [0xFE, 0x81, 0x00, 0xC3, 0x80];
    let mut out = vec![0u8; 129 + 64];
    let written = uncompress(&packed, &mut out);
    assert_eq!(written, 129);
    assert!(out.iter().take(129).all(|&b| b == 0xC3));
}

#[test]
fn short_copy_is_relative_to_current_position() {
    // Every count from 3 to 10, over every offset the matrix uses.
    let mut packed = Vec::new();
    let mut expected: Vec<u8> = Vec::new();
    // 256 bytes of 0x11 as the base.
    for _ in 0..4 {
        packed.push(0x80 | 63);
        packed.extend_from_slice(&[0x11; 63]);
        expected.extend_from_slice(&[0x11; 63]);
    }
    packed.push(0x80 | 1);
    packed.push(0x11);
    expected.push(0x11);

    for count in 3..=10usize {
        for back in [1usize, 3, 9, 27, 81, 243] {
            packed.push(((count - 3) << 4) as u8 | (back >> 8) as u8);
            packed.push((back & 0xFF) as u8);
            for _ in 0..count {
                let byte = expected[expected.len() - back];
                expected.push(byte);
            }
        }
    }
    packed.push(0x80);
    assert_eq!(run(&packed, expected.len(), 64), expected);
}

#[test]
fn forward_overlapping_copies() {
    let mut packed = Vec::new();
    let mut expected: Vec<u8> = Vec::new();
    packed.push(0x88); // literal run of 8
    packed.extend_from_slice(&[0x40; 8]);
    expected.extend_from_slice(&[0x40; 8]);

    // medium copy: count 63, offset 0
    packed.extend_from_slice(&[0xC0 | 60, 0x00, 0x00]);
    for i in 0..63usize {
        expected.push(expected[i]);
    }
    // medium copy: count 5, offset 3
    packed.extend_from_slice(&[0xC0 | 2, 0x03, 0x00]);
    for i in 0..5usize {
        expected.push(expected[3 + i]);
    }
    // long copy: count 300, offset 1
    packed.extend_from_slice(&[0xFF, 0x2C, 0x01, 0x01, 0x00]);
    for i in 0..300usize {
        expected.push(expected[1 + i]);
    }
    packed.push(0x80);
    assert_eq!(run(&packed, expected.len(), 64), expected);
}
