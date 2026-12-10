//! Parity tests for the LZO1X-1 compressor (`cnc_lzo1x_c`).
//! Compressed bytes pinned byte-for-byte against the original goto-based
//! vendor source by `cpp/harness/lzo1x_c_diff.cpp`; here round-trip through
//! the shipped decompressor crate and check the C ABI agrees with safe API.

use cnc_lzo1x_c;
use cnc_lzo1xd::{decompress, LZO_E_OK};

fn roundtrip(data: &[u8]) {
    let mut comp = vec![0u8; data.len() + data.len() / 16 + 1024];
    let mut dict = cnc_lzo1x_c::new_dict();
    let (rc, len) = unsafe { cnc_lzo1x_c::compress(data, &mut comp, &mut dict) };
    assert_eq!(rc, 0);
    let mut out = vec![0u8; data.len()];
    let (rc, got) = unsafe { decompress(&comp[..len], &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, data.len());
    assert_eq!(out, data);
}

#[test]
fn round_trips() {
    roundtrip(b"the quick brown fox jumps over the lazy dog 0123456789");
    roundtrip(&[]);
    roundtrip(&[42u8]);
    roundtrip(&[7u8; 1000]);
    let mut v = Vec::new();
    let mut seed = 12345u32;
    for _ in 0..5000 {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        v.push((seed >> 16) as u8);
    }
    roundtrip(&v);
}

#[test]
fn dictionary_is_the_right_size() {
    assert_eq!(cnc_lzo1x_c::new_dict().len(), cnc_lzo1x_c::MEM_COMPRESS);
    assert_eq!(
        cnc_lzo1x_c::MEM_COMPRESS,
        16384 * std::mem::size_of::<*const u8>()
    );
}

#[test]
fn c_abi_matches_safe_api() {
    let data = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab";
    let mut comp = vec![0u8; 4096];
    let mut dict = cnc_lzo1x_c::new_dict();
    let (rc, len) = unsafe { cnc_lzo1x_c::compress(data, &mut comp, &mut dict) };
    assert_eq!(rc, 0);
    let mut comp2 = vec![0u8; 4096];
    let mut dict2 = cnc_lzo1x_c::new_dict();
    let mut out_len: u32 = 0;
    let rc2 = unsafe {
        cnc_lzo1x_c::cnc_lzo1x_c_compress(
            data.as_ptr(),
            data.len() as u32,
            comp2.as_mut_ptr(),
            &mut out_len,
            dict2.as_mut_ptr() as *mut std::ffi::c_void,
        )
    };
    assert_eq!(rc2, 0);
    assert_eq!(out_len as usize, len);
    assert_eq!(&comp[..len], &comp2[..len]);
}
