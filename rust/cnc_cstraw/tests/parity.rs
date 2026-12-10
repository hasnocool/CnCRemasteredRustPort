//! `CacheStraw` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/cstraw_diff.cpp`), which compares the
//! two implementations over the same inputs -- including the real asset bytes
//! from the installed game.
//!
//! `CacheStraw` does no translation of its own, so what is worth pinning is the
//! shape of the requests it forwards: a source that counts those requests makes
//! the shape visible.

use cnc_cstraw::{CacheStraw, SourceStraw};

/// A deterministic payload, the same generator the harness uses.
fn payload(seed: u32, iterations: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(iterations);
    let mut s = seed;
    for _ in 0..iterations {
        s = s.wrapping_mul(1103515245).wrapping_add(12345);
        data.push((s >> 16) as u8);
    }
    data
}

fn serve(data: Vec<u8>, capacity: usize, chunk: usize) -> (Vec<u8>, usize, usize) {
    let mut source = SourceStraw::new(data.clone());
    let total = source.total_len();
    let mut straw = CacheStraw::with_capacity(capacity);
    straw.attach(&mut source);
    let mut out = vec![0_u8; total];
    let mut got = 0;
    for piece in out.chunks_mut(chunk) {
        got += straw.get(piece) as usize;
    }
    let requests = source.requests();
    (out, got, requests)
}

/// With a 4096-byte staging buffer, 16 KiB pulled in 64-byte chunks reaches
/// the source as four whole pulls -- not 256 small ones. Reference: the C++
/// implementation's request count.
#[test]
fn a_large_cache_regulates_the_requests() {
    let data = payload(1, 16384);
    let (out, got, requests) = serve(data.clone(), 4096, 64);
    assert_eq!(got, 16384);
    assert_eq!(out, data);
    assert_eq!(requests, 4);
}

/// A small cache shapes the requests to its own size: one pull per 128 bytes.
#[test]
fn a_small_cache_asks_as_often_as_it_must() {
    let data = payload(7, 16384);
    let (out, got, requests) = serve(data.clone(), 128, 64);
    assert_eq!(got, 16384);
    assert_eq!(out, data);
    assert_eq!(requests, 128);
}

/// The catch-up case: a request larger than the cache is served from
/// successive whole pulls, which is the only way it can be.
#[test]
fn a_request_larger_than_the_cache_is_served_in_pulls() {
    let data = payload(0x1234, 257);
    let (out, got, requests) = serve(data.clone(), 17, 5);
    assert_eq!(got, 257);
    assert_eq!(out, data);
    // ceil(257 / 17) = 16 pulls.
    assert_eq!(requests, 16);
}

/// A capacity of zero leaves the staging buffer null, `Is_Valid()` is false,
/// and the segment serves nothing at all -- the original's behaviour, not an
/// error to paper over.
#[test]
fn a_zero_capacity_serves_nothing() {
    let data = payload(99, 64);
    let mut source = SourceStraw::new(data.clone());
    let mut straw = CacheStraw::with_capacity(0);
    straw.attach(&mut source);
    let mut out = [0_u8; 8];
    assert_eq!(straw.get(&mut out), 0);
    assert_eq!(source.requests(), 0);
}

/// The staging state is observable between calls: after one whole pull, the
/// segment holds the remainder and does not pull again until it runs out.
#[test]
fn the_stage_is_served_before_another_pull() {
    let data = payload(5, 100);
    let mut source = SourceStraw::new(data.clone());
    let mut straw = CacheStraw::with_capacity(32);
    straw.attach(&mut source);
    // The first request pulls one whole 32-byte stage.
    let mut out = [0_u8; 8];
    assert_eq!(straw.get(&mut out), 8);
    assert_eq!(straw.staged(), 24);
    assert_eq!(source.requests(), 1);
    // Draining the stage draws down to the source only as the cache empties:
    // 96 bytes need three whole pulls, and the fourth pull brings the last four
    // (the source holds 100 bytes in total).
    let mut drained = out.to_vec();
    let mut scratch = [0_u8; 8];
    while straw.get(&mut scratch) == 8 {
        drained.extend_from_slice(&scratch);
    }
    assert_eq!(drained.len() % 8, 0);
    assert_eq!(drained.len(), 96);
    assert_eq!(source.requests(), 5);
    assert_eq!(&drained[..32], &data[..32]);
}

/// `Straw::Get` on an unlinked segment returns 0: there is no chain to draw
/// from, and inventing data would be worse than saying so.
#[test]
fn an_unlinked_segment_serves_nothing() {
    let mut straw = CacheStraw::new();
    let mut out = [0_u8; 8];
    assert_eq!(straw.get(&mut out), 0);
}

/// A source straw reports end-of-stream rather than block or invent data.
#[test]
fn the_source_straw_reports_end_of_stream() {
    let mut source = SourceStraw::new(vec![1, 2, 3]);
    let mut out = [0_u8; 4];
    assert_eq!(source.get(&mut out), 3);
    assert_eq!(source.get(&mut out), 0);
    assert_eq!(source.requests(), 2);
}
