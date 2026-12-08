use cnc_crc::CrcEngine;

#[test]
fn empty_matches_constructor_value() {
    for seed in [0u32, 1, 0x1234_5678, 0x8000_0000, 0xffff_ffff] {
        let engine = CrcEngine::new(seed);
        assert_eq!(engine.value(), seed, "empty CRC is the seed");
    }
}

#[test]
fn byte_stream_equals_block() {
    let data: Vec<u8> = (0..=255u8).cycle().take(4096).collect();
    for seed in [0u32, 1, 0x1234_5678, 0x8000_0000, 0xffff_ffff] {
        let mut block = CrcEngine::new(seed);
        let block_value = block.update(&data);

        let mut stream = CrcEngine::new(seed);
        for &byte in &data {
            stream.update_byte(byte);
        }
        assert_eq!(stream.value(), block_value, "seed {seed:#x}");
        assert_eq!(stream.value(), block.value());
    }
}

#[test]
fn unaligned_input_matches_aligned() {
    let storage: Vec<u8> = (0..=255u8).cycle().take(1024 + 8).collect();
    for offset in 0..4usize {
        let slice = &storage[offset..offset + 1024];
        let mut a = CrcEngine::new(0);
        let mut b = CrcEngine::new(0);
        assert_eq!(
            a.update(slice),
            b.update(&slice.to_vec()),
            "offset {offset}"
        );
    }
}

#[test]
fn known_values_are_stable() {
    // Produced by the original C++ CRCEngine on 32-bit Windows semantics.
    // These guard against accidental changes to the translated algorithm.
    let cases: &[(&[u8], u32)] = &[
        (b"", 0x0000_0000),
        (b"a", 0x0000_0061),
        (b"abc", 0x0063_6261),
        (b"message digest", 0xe800_1027),
        (b"123456789", 0x413b_3568),
    ];
    for (data, expected) in cases {
        let mut engine = CrcEngine::new(0);
        assert_eq!(engine.update(data), *expected, "{data:?}");
    }
}
