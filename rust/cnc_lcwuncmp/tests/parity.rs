use cnc_lcwuncmp::uncompress;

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

#[test]
fn every_opcode_once() {
    let mut out = vec![0u8; ALL_OPCODES_EXPECTED.len() + 64];
    let written = uncompress(ALL_OPCODES_PACKED, &mut out);
    assert_eq!(written, ALL_OPCODES_EXPECTED.len() as u32);
    assert_eq!(&out[..written as usize], ALL_OPCODES_EXPECTED);
}

#[test]
fn bytes_after_the_end_marker_are_ignored() {
    let mut packed = ALL_OPCODES_PACKED.to_vec();
    packed.extend_from_slice(b"JUNK");
    let mut out = vec![0u8; ALL_OPCODES_EXPECTED.len() + 64];
    let written = uncompress(&packed, &mut out);
    assert_eq!(written, ALL_OPCODES_EXPECTED.len() as u32);
    assert_eq!(&out[..written as usize], ALL_OPCODES_EXPECTED);
}

#[test]
fn run_opcode_alignment_paths() {
    // The long-run branch aligns the destination with
    // `dest_ptr + 4 - (dest_ptr & 3)` and then fills in word pairs. The same
    // packet at four destination alignments must produce the same bytes.
    let packed = [0xFE, 100, 0x00, 0x5A, 0x80];
    let expected = [0x5A; 100];
    for align in 0..4usize {
        let mut out = vec![0u8; 100 + align + 64];
        let written = uncompress(&packed, &mut out[align..]);
        assert_eq!(written, 100u32, "align {align}");
        assert_eq!(&out[align..align + 100], &expected, "align {align}");
    }
}
