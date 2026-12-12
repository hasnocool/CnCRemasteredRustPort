//! Parity pins for `REDALERT/VORTEX.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/vortex_diff.cpp`,
//! 832 checks) compares the same behaviours against the C++
//! original over the scripted stub.
//!
//! Theater note: shipped `Setup_Remap_Tables` indexes the static
//! `_remaps[3]` (`TEMP_VTX.PAL`/`SNOW_VTX.PAL`/`INTR_VTX.PAL`) by
//! `(int)Theater`. Shipped `DEFINES.H` orders the enum
//! TEMPERATE=0, SNOW=1, INTERIOR=2, so shipped indices stay in
//! bounds. The stub header (`vortexstub.h`) uses the TD-style
//! ordering DESERT=0, JUNGLE=1, TEMPERATE=2, WINTER=3, SNOW=4,
//! INTERIOR=5, so only DESERT (0) and TEMPERATE (2) index
//! `_remaps[3]` in bounds (the rest read out of bounds in the
//! shipped code and are not pinned here). Under the stub enum,
//! TEMPERATE selects `_remaps[2]` (`INTR_VTX.PAL`) and DESERT
//! selects `_remaps[0]` (`TEMP_VTX.PAL`); both take the same
//! read-or-build path, differing only in the file staged.

use cnc_vortex::*;

// Stub-header TheaterType values (see module note above).
const THEATER_DESERT: TheaterType = 0;
const THEATER_TEMPERATE: TheaterType = 2;
// ChronalVortexClass::AnimStateType values.
const STATE_GROW: ChronalVortexClass_AnimStateType = 0;
const STATE_ROTATE: ChronalVortexClass_AnimStateType = 1;
const STATE_SHRINK: ChronalVortexClass_AnimStateType = 2;

fn reset() {
    record_reset();
}
fn bit(r: &ChronalVortexClass, b: u32) -> i32 {
    (r.VortexFlags >> b) & 1
}
fn set_bit(r: &mut ChronalVortexClass, b: u32) {
    r.VortexFlags |= 1 << b;
}
fn clear_bit(r: &mut ChronalVortexClass, b: u32) {
    r.VortexFlags &= !(1 << b);
}

fn ctor_defaults() {
    reset();
    let v = Vortex::new();
    let r = unsafe { &*v.raw() };
    // Shipped ctor: Active=0, Theater=THEATER_NONE, Speed=Range=10,
    // Damage=200, RenderBuffer=NULL.
    assert_eq!(bit(r, 0), 0);
    assert_eq!(r.Theater, TheaterType_THEATER_NONE);
    assert_eq!(r.Speed, 10);
    assert_eq!(r.Range, 10);
    assert_eq!(r.Damage, 200);
    assert!(r.RenderBuffer.is_null());
    assert_eq!(r.Position, 0);
    assert_eq!(r.State, STATE_GROW);
}

#[test]
fn bitfield_word_layout() {
    // VORTEX.H: four signed `int :1` share one word before Theater.
    assert_eq!(
        std::mem::offset_of!(ChronalVortexClass, Theater),
        std::mem::offset_of!(ChronalVortexClass, VortexFlags) + 4
    );
}

fn appear_disappear_hide_show_stop() {
    unsafe {
        reset();
        frame_set(100);
        random_set(7);
        let mut v = Vortex::new();
        let r = &mut *v.raw();

        // Appear(0x00020003): lepton (3,2) -> pixel (0,0) via
        // Lepton_To_Pixel ((3*24+128)/256 = 0), minus 32 -> (-32,-32),
        // Pixel_To_Lepton(-32) = (-32*256+12-23)/24 = -341 (trunc).
        // Position = XY_Coord(-341,-341) = 0xFEABFEAB.
        v.appear(0x0002_0003);
        assert_eq!(r.Position, 0xFEAB_FEAB_u32.cast_signed());
        assert_eq!(r.AnimateDir, 1);
        assert_eq!(r.AnimateFrame, 0);
        assert_eq!(r.State, STATE_GROW);
        assert_eq!(bit(r, 0), 1);
        assert_eq!(r.Animate, 0);
        assert_eq!(bit(r, 1), 0);
        assert_eq!(r.LastAttackFrame, 100);
        assert_eq!(r.TargetObject, 0); // TARGET_NONE
        assert_eq!(r.ZapFrame, 0);
        assert_eq!(bit(r, 3), 0);
        assert_eq!(bit(r, 2), 0);
        assert_eq!(r.XDir, 0);
        assert_eq!(r.YDir, 0);
        // Desired dirs: Random_Pick(-Speed, Speed) clamped to scripted 7.
        assert_eq!(r.DesiredXDir, 7);
        assert_eq!(r.DesiredYDir, 7);
        assert_eq!((*record_get()).RandomCalls, 2);

        // Appear while active is a no-op (shipped early return).
        v.appear(0x0009_0009);
        assert_eq!(r.Position, 0xFEAB_FEAB_u32.cast_signed());
        assert_eq!((*record_get()).RandomCalls, 2);

        // Hide (not shutting down) sets StartHiding only.
        v.hide();
        assert_eq!(bit(r, 2), 1);
        assert_eq!(bit(r, 3), 0);
        assert_eq!(bit(r, 0), 1);

        // Show while not hidden and not shrinking just clears StartHiding.
        v.show();
        assert_eq!(bit(r, 2), 0);
        assert_eq!(r.State, STATE_GROW);

        // Show while shrinking reverses to GROW with mirrored frame:
        // AnimateFrame = VORTEX_FRAMES(16) - AnimateFrame.
        r.State = STATE_SHRINK;
        r.AnimateFrame = 5;
        v.show();
        assert_eq!(r.State, STATE_GROW);
        assert_eq!(r.AnimateFrame, 11);

        // Disappear while visible arms shutdown, stays active.
        v.disappear();
        assert_eq!(bit(r, 1), 1);
        assert_eq!(bit(r, 0), 1);

        // Hide/Show are no-ops while shutting down.
        clear_bit(r, 2);
        v.hide();
        assert_eq!(bit(r, 2), 0);
        r.State = STATE_SHRINK;
        r.AnimateFrame = 3;
        v.show();
        assert_eq!(r.State, STATE_SHRINK);
        assert_eq!(r.AnimateFrame, 3);

        // Stop deactivates outright.
        v.stop();
        assert_eq!(bit(r, 0), 0);
        // Stop on inactive vortex is a no-op.
        v.stop();
        assert_eq!(bit(r, 0), 0);

        // Disappear while hidden deactivates immediately.
        let mut v2 = Vortex::new();
        let r2 = &mut *v2.raw();
        set_bit(r2, 0);
        set_bit(r2, 3);
        v2.disappear();
        assert_eq!(bit(r2, 0), 0);
        assert_eq!(bit(r2, 1), 0);

        // Show from hidden resets the grow state.
        let mut v3 = Vortex::new();
        let r3 = &mut *v3.raw();
        set_bit(r3, 0);
        set_bit(r3, 3);
        set_bit(r3, 2);
        r3.AnimateFrame = 9;
        r3.State = STATE_ROTATE;
        r3.XDir = 4;
        r3.YDir = -4;
        v3.show();
        assert_eq!(bit(r3, 3), 0);
        assert_eq!(bit(r3, 2), 0);
        assert_eq!(r3.AnimateFrame, 0);
        assert_eq!(r3.State, STATE_GROW);
        assert_eq!(r3.XDir, 0);
        assert_eq!(r3.YDir, 0);
    }
}

fn ai_inactive_and_first_frames() {
    unsafe {
        reset();
        frame_set(1000);
        random_set(0);
        let mut v = Vortex::new();
        let r = &mut *v.raw();

        // AI on an inactive vortex does nothing at all.
        v.ai();
        assert_eq!(r.AnimateFrame, 0);
        assert_eq!(r.Animate, 0);
        assert_eq!((*record_get()).RandomCalls, 0);

        v.appear(0x0001_0001);
        assert_eq!((*record_get()).RandomCalls, 2);
        let pos = r.Position;

        // Frame 1: Movement (zero dirs, Desired 0), Zap_Target skipped
        // (no legal target), AnimateFrame 0->1, Animate toggles to 1.
        v.ai();
        assert_eq!(r.AnimateFrame, 1);
        assert_eq!(r.Animate, 1);
        assert_eq!(r.Position, pos);
        assert_eq!(r.State, STATE_GROW);

        // Frame 2: Animate==1 skips the animation block, toggles to 0.
        v.ai();
        assert_eq!(r.AnimateFrame, 1);
        assert_eq!(r.Animate, 0);
    }
}

fn setup_remap_tables_temperate_and_desert() {
    unsafe {
        reset();
        let mut v = Vortex::new();
        let r = &mut *v.raw();

        // File available: tables are read verbatim (4096 bytes staged).
        let fill: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        file_set(1, fill.as_ptr(), fill.len() as i32);
        v.setup_remap_tables(THEATER_TEMPERATE);
        assert_eq!(r.Theater, THEATER_TEMPERATE);
        assert_eq!((*record_get()).FileReadCalls, 1);
        assert_eq!((*record_get()).FileWriteCalls, 0);
        assert_eq!(&r.VortexRemapTables[0][..], &fill[..256]);
        assert_eq!(&r.VortexRemapTables[15][..], &fill[3840..]);
        // LightningRemap: identity except 192..=199 -> 208..=215.
        for (i, &got) in r.LightningRemap.iter().enumerate() {
            let want = if (192..=199).contains(&i) {
                (i + 16) as u8
            } else {
                i as u8
            };
            assert_eq!(got, want, "lightning[{i}]");
        }

        // Same theater again: no reload (counts unchanged), but the
        // lightning table is rebuilt unconditionally.
        r.LightningRemap[10] = 99;
        r.LightningRemap[192] = 0;
        r.VortexRemapTables[0][0] = 42;
        v.setup_remap_tables(THEATER_TEMPERATE);
        assert_eq!((*record_get()).FileReadCalls, 1);
        assert_eq!((*record_get()).FileWriteCalls, 0);
        assert_eq!(r.LightningRemap[10], 10);
        assert_eq!(r.LightningRemap[192], 208);
        assert_eq!(r.VortexRemapTables[0][0], 42);

        // Theater change (DESERT, _remaps[0]) reloads from file again.
        v.setup_remap_tables(THEATER_DESERT);
        assert_eq!(r.Theater, THEATER_DESERT);
        assert_eq!((*record_get()).FileReadCalls, 2);
        assert_eq!((*record_get()).FileWriteCalls, 0);
        assert_eq!(r.VortexRemapTables[0][0], fill[0]);

        // File unavailable on a fresh vortex: the 16 fading tables are
        // built from the (zeroed) GamePalette and written out. Every
        // non-exempt index maps to the first eligible color (1, diff 0
        // against black); exempt indices (0, cycle 96..=102, pulse 255,
        // ember 103) map to themselves.
        reset();
        let mut v2 = Vortex::new();
        let r2 = &mut *v2.raw();
        file_set(0, std::ptr::null(), 0);
        v2.setup_remap_tables(THEATER_TEMPERATE);
        assert_eq!(r2.Theater, THEATER_TEMPERATE);
        assert_eq!((*record_get()).FileReadCalls, 0);
        assert_eq!((*record_get()).FileWriteCalls, 1);
        for (shade, row) in r2.VortexRemapTables.iter().enumerate() {
            for (idx, &got) in row.iter().enumerate() {
                let exempt = idx == 0 || (96..=102).contains(&idx) || idx == 255 || idx == 103;
                let want = if exempt { idx as u8 } else { 1 };
                assert_eq!(got, want, "shade{shade}[{idx}]");
            }
        }
        assert_eq!(r2.LightningRemap[192], 208);
        assert_eq!(r2.LightningRemap[199], 215);
        assert_eq!(r2.LightningRemap[200], 200);

        // Switching to DESERT with no file rebuilds + rewrites again.
        v2.setup_remap_tables(THEATER_DESERT);
        assert_eq!(r2.Theater, THEATER_DESERT);
        assert_eq!((*record_get()).FileWriteCalls, 2);
    }
}

fn render_and_set_redraw() {
    unsafe {
        reset();
        random_set(0);
        let mut v = Vortex::new();
        let r = &mut *v.raw();

        // Render while inactive: no MFCD lookup.
        v.render();
        assert_eq!((*record_get()).MFCDCalls, 0);
        // Set_Redraw while inactive: no cells flagged.
        v.set_redraw();
        assert_eq!((*record_get()).RedrawObjectsCalls, 0);

        v.appear(0x0001_0001);
        // MFCD absent (default): one Retrieve, RenderBuffer never built.
        v.render();
        assert_eq!((*record_get()).MFCDCalls, 1);
        assert!(r.RenderBuffer.is_null());

        // Set_Redraw over the 5x5 cell neighborhood clamped to the
        // map: Position cell is (-1,-1) (lepton -341), so x/y run
        // 0..3 -> 3x3 = 9 cells.
        v.set_redraw();
        assert_eq!((*record_get()).RedrawObjectsCalls, 9);
    }
}

#[test]
fn vortex_parity_suite() {
    // Debug frames for Setup_Remap_Tables/Build_Fading_Table overflow
    // the default test-thread stack; run the suite on a big stack.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            ctor_defaults();
            appear_disappear_hide_show_stop();
            ai_inactive_and_first_frames();
            setup_remap_tables_temperate_and_desert();
            render_and_set_redraw();
        })
        .unwrap()
        .join()
        .unwrap();
}
