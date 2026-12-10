//! Parity pins for the nine MGen register wrappers (`REDALERT/MPLIB.CPP`),
//! read off the shipped source. The C++ differential harness
//! (`cpp/harness/mplib_diff.cpp`) compares the same behaviour against
//! the extraction over the `int386` recorder stub.
//!
//! The recorder is a process global, so the scenario runs as one
//! sequential test. The `MGENVXD_*` constants are the stub's values
//! (the vendor `mgenord.h` is absent from the shipped tree; see
//! `mplibstub.h`) -- what is pinned here is the shipped framing
//! `ORD << 16 | DEVICE_ID`, the interrupt numbers (`0x2f` / `0x48`
//! from `MPLIB.CPP:25,35,46`), which registers each entry point
//! writes, and which register it returns.

use cnc_mplib::{
    mgen_flush_nodes, mgen_get_master_node, mgen_get_node, mgen_get_queue_ctr, mgen_m_count,
    mgen_move_to, mgen_sanity_check, out_eax_set, out_ecx_set, post_windows_message, record_get,
    record_reset, yield_, CHUNNEL_INT, DPMIAPI_POST_WINDOWS_ORD, MGENVXD_DEVICE_ID,
    MGENVXD_FLUSHNODE_ORD, MGENVXD_GETNODE_ORD, MGENVXD_GETQUEUECTR_ORD, MGENVXD_MASTERNODE_ORD,
    MGENVXD_MCOUNT_ORD, MGENVXD_MOVENODE_ORD, MGENVXD_SANITYCHECK_ORD,
};

fn framed(ord: u32) -> u32 {
    (ord << 16) | MGENVXD_DEVICE_ID
}

#[test]
fn constants() {
    assert_eq!(CHUNNEL_INT, 0x48);
    assert_eq!(MGENVXD_DEVICE_ID, 0x4D47);
    // Ordinals are distinct stub values (mplibstub.h).
    let ords = [
        DPMIAPI_POST_WINDOWS_ORD,
        MGENVXD_GETQUEUECTR_ORD,
        MGENVXD_MOVENODE_ORD,
        MGENVXD_GETNODE_ORD,
        MGENVXD_MASTERNODE_ORD,
        MGENVXD_FLUSHNODE_ORD,
        MGENVXD_MCOUNT_ORD,
        MGENVXD_SANITYCHECK_ORD,
    ];
    for i in 0..ords.len() {
        for j in i + 1..ords.len() {
            assert_ne!(ords[i], ords[j]);
        }
    }
}

#[test]
fn sequential_scenario() {
    // Yield: int 0x2f, w.ax = 0x1680 (MPLIB.CPP:29-36).
    record_reset();
    yield_();
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.Int386Calls, 1);
        assert_eq!(rec.LastInt, 0x2f);
        assert_eq!(rec.InAx, 0x1680);
    }

    // PostWindowsMessage: int 0x48, eax framed, ebx = ecx = 0 (:38-47).
    record_reset();
    post_windows_message();
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.LastInt, CHUNNEL_INT);
        assert_eq!(rec.InEax, framed(DPMIAPI_POST_WINDOWS_ORD));
        assert_eq!(rec.InEbx, 0);
        assert_eq!(rec.InEcx, 0);
    }

    // MGenGetQueueCtr: ebx = qNo, returns eax (:49-58).
    record_reset();
    out_eax_set(0x1111_2222);
    assert_eq!(mgen_get_queue_ctr(7), 0x1111_2222u32 as i32);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.LastInt, CHUNNEL_INT);
        assert_eq!(rec.InEax, framed(MGENVXD_GETQUEUECTR_ORD));
        assert_eq!(rec.InEbx, 7);
    }

    // MGenMoveTo: ebx = qFrom, ecx = qTo, returns (RTQ_NODE *)eax (:60-70).
    record_reset();
    out_eax_set(0x3344);
    assert_eq!(mgen_move_to(3, 9) as u32, 0x3344);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.InEax, framed(MGENVXD_MOVENODE_ORD));
        assert_eq!(rec.InEbx, 3);
        assert_eq!(rec.InEcx, 9);
    }

    // MGenGetNode: ebx = q, returns (RTQ_NODE *)eax (:72-81).
    record_reset();
    out_eax_set(0x5566);
    assert_eq!(mgen_get_node(5) as u32, 0x5566);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.InEax, framed(MGENVXD_GETNODE_ORD));
        assert_eq!(rec.InEbx, 5);
    }

    // MGenGetMasterNode: *size = ecx, returns (RTQ_NODE *)eax (:83-92).
    record_reset();
    out_eax_set(0x7788);
    out_ecx_set(0x99AA);
    let mut size: u32 = 0;
    assert_eq!(mgen_get_master_node(&mut size) as u32, 0x7788);
    assert_eq!(size, 0x99AA);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.InEax, framed(MGENVXD_MASTERNODE_ORD));
    }

    // MGenFlushNodes: ebx = qFrom, ecx = qTo, returns eax (:94-104).
    record_reset();
    out_eax_set(0x1357);
    assert_eq!(mgen_flush_nodes(2, 4), 0x1357);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.InEax, framed(MGENVXD_FLUSHNODE_ORD));
        assert_eq!(rec.InEbx, 2);
        assert_eq!(rec.InEcx, 4);
    }

    // MGenMCount: ebx = lower, ecx = upper, returns eax (:106-116).
    record_reset();
    out_eax_set(0x2468);
    assert_eq!(mgen_m_count(0xAAAA, 0xBBBB), 0x2468);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.InEax, framed(MGENVXD_MCOUNT_ORD));
        assert_eq!(rec.InEbx, 0xAAAA);
        assert_eq!(rec.InEcx, 0xBBBB);
    }

    // MGenSanityCheck: eax framed, returns eax (:118-126).
    record_reset();
    out_eax_set(0x0BAD);
    assert_eq!(mgen_sanity_check(), 0x0BAD);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.LastInt, CHUNNEL_INT);
        assert_eq!(rec.InEax, framed(MGENVXD_SANITYCHECK_ORD));
        assert_eq!(rec.Int386Calls, 1);
    }
}
