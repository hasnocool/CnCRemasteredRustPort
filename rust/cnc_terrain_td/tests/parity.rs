// Parity pins read off the shipped TD terrain unit (`TIBERIANDAWN/TERRAIN.CPP`)
// and its closure bodies (`STAGE.H`, `OBJECT.CPP` ctor, `ABSTRACT.H` ctor).

use cnc_terrain_td::{
    record_ptr, record_reset, register_trigger, set_build_frame_count_return, set_cell_monolith,
    set_generally_clear_return, set_irandom_return, set_is_selected_return,
    set_normalize_delay_return, set_object_mark_return, set_occupy, set_overlap, set_radar_icon,
    set_random_return, set_take_damage_damage_out, set_take_damage_return, set_theater, set_type,
    trigger_attach_count, DirType_DIR_N, FacingType_FACING_NONE, MarkType_MARK_CHANGE,
    MarkType_MARK_DOWN, MarkType_MARK_UP, MoveType_MOVE_NO, MoveType_MOVE_OK,
    ResultType_RESULT_DESTROYED, ResultType_RESULT_NONE, Terrain, TerrainType_TERRAIN_BLOSSOMTREE1,
    TerrainType_TERRAIN_COUNT, TerrainType_TERRAIN_NONE, TerrainType_TERRAIN_TREE1,
    WarheadType_WARHEAD_FIRE, WarheadType_WARHEAD_HE, WarheadType_WARHEAD_SA,
    WarheadType_WARHEAD_SPORE, XY_Coord_5,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn xy(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_5(x, y) }
}

fn rec() -> cnc_terrain_td::Record {
    unsafe { *record_ptr() }
}

/// Type 0 (TREE1): wood/flammable, strength 10, centerbase (256,512), theater bit0.
fn setup_tree_type() {
    set_type(
        TerrainType_TERRAIN_TREE1 as usize,
        TerrainType_TERRAIN_TREE1,
        xy(1, 2),
        1,
        0,
        0,
        cnc_terrain_td::ArmorType_ARMOR_WOOD,
        10,
        1,
        0,
        b"TREE1",
    );
}

#[test]
fn enums_are_shipped_values() {
    assert_eq!(TerrainType_TERRAIN_BLOSSOMTREE1, 18);
    assert_eq!(TerrainType_TERRAIN_COUNT, 32);
    assert_eq!(WarheadType_WARHEAD_SPORE, 9);
    assert_eq!(TerrainType_TERRAIN_NONE, -1);
    assert_eq!(WarheadType_WARHEAD_SA, 0);
    assert_eq!(WarheadType_WARHEAD_FIRE, 3);
    assert_eq!(ResultType_RESULT_DESTROYED, 4);
    assert_eq!(MoveType_MOVE_NO, 5);
}

#[test]
fn constructor_no_cell_initialises_base() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    // Abstract/Object ctor: Coord=0xFFFFFFFF, IsInLimbo=true, Strength=255
    // then body Strength=MaxStrength; operator new's Set_Active survives.
    assert_eq!(t.get_coord(), 0xFFFF_FFFF);
    assert_eq!(t.get_strength(), 10);
    assert_eq!(t.get_is_active(), 1);
    assert_eq!(t.get_is_in_limbo(), 1);
    assert_eq!(t.get_id(), 0);
    assert_eq!(t.get_is_on_fire(), 0);
    assert_eq!(t.get_is_crumbling(), 0);
    assert_eq!(t.get_is_blossoming(), 0);
    assert_eq!(t.get_is_barnacled(), 0);
    assert_eq!(t.get_is_sporing(), 0);
    assert_eq!(t.class_type(), TerrainType_TERRAIN_TREE1);
    let r = rec();
    assert_eq!(r.PoolAllocate_Calls, 1);
    assert_eq!(r.TypePtr_Calls, 0); // TD ctor uses TerrainTypeClass::As_Reference
}

#[test]
fn constructor_bad_theater_unlimbo_deletes() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_theater(1); // type theater mask is only bit0 -> Unlimbo fails
    let t = Terrain::new(TerrainType_TERRAIN_TREE1, 100);
    assert_eq!(t.get_is_active(), 0);
    let r = rec();
    assert_eq!(r.PoolFree_Calls, 1);
    assert_eq!(r.ObjectUnlimbo_Calls, 0);
}

#[test]
fn constructor_good_theater_unlimbos() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_theater(0);
    let t = Terrain::new(TerrainType_TERRAIN_TREE1, 100);
    assert_eq!(t.get_is_active(), 1);
    let r = rec();
    assert_eq!(r.ObjectUnlimbo_Calls, 1);
    assert_eq!(r.ObjectUnlimbo_LastCoord, 25600); // Cell_Coord(100)
    assert_eq!(r.ObjectUnlimbo_LastDir, DirType_DIR_N as i32);
}

#[test]
fn take_damage_small_arms_and_immune_blocked() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    let mut dmg = 5;
    let res = t.take_damage(&mut dmg, 0, WarheadType_WARHEAD_SA, std::ptr::null_mut());
    assert_eq!(res, ResultType_RESULT_NONE);
    assert_eq!(rec().TakeDamage_Calls, 0);
    // Immune type blocks too.
    set_type(
        TerrainType_TERRAIN_TREE1 as usize,
        TerrainType_TERRAIN_TREE1,
        xy(1, 2),
        1,
        0,
        1,
        cnc_terrain_td::ArmorType_ARMOR_WOOD,
        10,
        1,
        0,
        b"TREE1",
    );
    let mut t2 = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    let mut dmg2 = 5;
    let res2 = t2.take_damage(&mut dmg2, 0, WarheadType_WARHEAD_HE, std::ptr::null_mut());
    assert_eq!(res2, ResultType_RESULT_NONE);
    assert_eq!(rec().TakeDamage_Calls, 0);
}

#[test]
fn take_damage_destroyed_starts_crumble() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_take_damage_return(ResultType_RESULT_DESTROYED as i32);
    set_take_damage_damage_out(0);
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    let mut dmg = 9;
    let res = t.take_damage(&mut dmg, 3, WarheadType_WARHEAD_HE, std::ptr::null_mut());
    assert_eq!(res, ResultType_RESULT_DESTROYED);
    assert_eq!(dmg, 0);
    let r = rec();
    assert_eq!(r.TakeDamage_LastDamageIn, 9);
    assert_eq!(r.TakeDamage_LastWarhead, WarheadType_WARHEAD_HE as i32);
    assert_eq!(r.DetachAll_Calls, 1);
    assert_eq!(r.ShortenAnims_Calls, 0);
    assert_eq!(t.get_is_crumbling(), 1);
    assert_eq!(t.get_stage(), 0);
}

#[test]
fn take_damage_fire_catches_fire() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_take_damage_damage_out(4);
    t_setup_coord();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    let mut dmg = 9;
    let res = t.take_damage(&mut dmg, 0, WarheadType_WARHEAD_FIRE, std::ptr::null_mut());
    assert_eq!(res, ResultType_RESULT_NONE);
    assert_eq!(dmg, 4);
    assert_eq!(t.get_is_on_fire(), 1);
    let r = rec();
    assert_eq!(r.AnimCtor_Calls, 2);
    assert_eq!(r.AnimAttach_Calls, 2);
}

fn t_setup_coord() {}

#[test]
fn mark_branches() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_overlap(0, 7);
    set_occupy(0, 9);
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512)); // cell x=1,y=2 -> cell 257
                               // Object mark fails -> false, no map calls.
    set_object_mark_return(0);
    assert!(!t.mark(MarkType_MARK_UP));
    assert_eq!(rec().MapPickUp_Calls, 0);
    set_object_mark_return(1);
    assert!(t.mark(MarkType_MARK_UP));
    assert_eq!(rec().MapPickUp_LastCell, 257);
    assert_eq!(rec().MapPickUp_LastId, t.get_id());
    assert!(t.mark(MarkType_MARK_DOWN));
    assert_eq!(rec().MapPlaceDown_LastCell, 257);
    assert!(t.mark(MarkType_MARK_CHANGE));
    let r = rec();
    assert_eq!(r.MapRefresh_Calls, 2);
    assert_eq!(r.MapRefresh_LastCell, 257);
    assert_eq!(r.MapRefresh_FirstValue, 9); // last refresh is Occupy_List
}

#[test]
fn draw_it_shapenum_and_flags() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    t.set_strength(10);
    t.draw_it(10, 20, 0);
    let r = rec();
    assert_eq!(r.DrawShape_Calls, 1);
    assert_eq!(r.DrawShape_LastShapenum, 0);
    assert_eq!(r.DrawShape_LastFlags, 0x1010); // SHAPE_WIN_REL|SHAPE_GHOST
    assert_eq!(r.DrawShape_TheaterAtCall, 1);
    assert_eq!(r.DrawShape_FadingIsMap, 1);
    assert_eq!(r.DrawShape_GhostIsMap, 1);
    // Weak + selected/debug -> shapenum 1, fading flag added.
    t.set_strength(1);
    cnc_terrain_td::set_debug_map(true);
    set_is_selected_return(1);
    t.draw_it(10, 20, 0);
    let r = rec();
    assert_eq!(r.DrawShape_LastShapenum, 1);
    assert_eq!(r.DrawShape_LastFlags, 0x1110);
    // Crumbling: shapenum = stage + 1.
    t.set_is_crumbling(1);
    t.set_stage(3);
    t.draw_it(10, 20, 0);
    assert_eq!(rec().DrawShape_LastShapenum, 4);
    // (TD Draw_It reads Class->Get_Image_Data() directly, so the
    // ObjectClass image-null recorder does not gate the draw.)
}

#[test]
fn can_enter_cell_bounds_and_clear() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_occupy(0, 0);
    set_occupy(1, 32767);
    let t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    assert_eq!(
        t.can_enter_cell(20000, FacingType_FACING_NONE),
        MoveType_MOVE_NO
    );
    assert_eq!(
        t.can_enter_cell(100, FacingType_FACING_NONE),
        MoveType_MOVE_OK
    );
    set_generally_clear_return(0);
    assert_eq!(
        t.can_enter_cell(100, FacingType_FACING_NONE),
        MoveType_MOVE_NO
    );
    assert_eq!(rec().CellGenerallyClear_Calls, 2);
}

#[test]
fn can_enter_cell_uses_generally_clear() {
    let _s = serial();
    record_reset();
    set_type(
        TerrainType_TERRAIN_TREE1 as usize,
        TerrainType_TERRAIN_TREE1,
        xy(1, 2),
        1,
        1,
        0,
        cnc_terrain_td::ArmorType_ARMOR_WOOD,
        10,
        1,
        0,
        b"TREE1",
    );
    set_occupy(0, 0);
    set_occupy(1, 32767);
    set_generally_clear_return(0);
    let t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    assert_eq!(
        t.can_enter_cell(100, FacingType_FACING_NONE),
        MoveType_MOVE_NO
    );
    assert_eq!(rec().CellGenerallyClear_Calls, 1);
}

#[test]
fn catch_fire_and_fire_out() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    assert!(t.catch_fire());
    assert_eq!(t.get_is_on_fire(), 1);
    let r = rec();
    assert_eq!(r.AnimCtor_Calls, 2);
    assert_eq!(r.AnimCtor_LastDuration, 15);
    // Already on fire -> false.
    assert!(!t.catch_fire());
    // Fire out with strength 0 -> detach, mark, crumble, smoke anim.
    t.set_strength(0);
    t.fire_out();
    assert_eq!(t.get_is_on_fire(), 0);
    assert_eq!(t.get_is_crumbling(), 1);
    let r = rec();
    assert_eq!(r.DetachAll_Calls, 1);
    assert_eq!(r.AnimCtor_Calls, 3);
    assert_eq!(
        r.AnimCtor_LastType,
        cnc_terrain_td::AnimType_ANIM_SMOKE_M as i32
    );
}

#[test]
fn limbo_clears_monolith_when_not_in_limbo() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    t.set_is_in_limbo(0);
    set_cell_monolith(257, true);
    assert!(t.limbo());
    assert!(!cnc_terrain_td::get_cell_monolith(257));
    assert_eq!(rec().ObjectLimbo_Calls, 1);
    // In limbo -> monolith untouched.
    t.set_is_in_limbo(1);
    set_cell_monolith(257, true);
    assert!(t.limbo());
    assert!(cnc_terrain_td::get_cell_monolith(257));
}

#[test]
fn coords_center_sort_target() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    t.set_height(100);
    assert_eq!(t.center_coord(), xy(257, 514));
    assert_eq!(t.sort_y(), xy(257, 514));
    // TD Target_Coord is inline Sort_Y() (TERRAIN.H).
    assert_eq!(t.target_coord(), xy(257, 514));
}

#[test]
fn radar_icon_offsets() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    set_radar_icon(2, 2);
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512)); // base cell (1,2)=257
    let icon = t.radar_icon(257);
    assert!(!icon.is_null());
    // buf[2 + 0*9] == 1
    assert_eq!(unsafe { *icon }, 1);
    let icon2 = t.radar_icon(258); // xdiff 1 -> iconnum 1 -> buf[2+9]=10
    assert_eq!(unsafe { *icon2 }, 10);
    assert!(t.radar_icon(259).is_null()); // xdiff 2 == width
}

#[test]
fn ai_crumble_deletes_and_blossom_spores() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.ai();
    assert_eq!(rec().ObjectAI_Calls, 1);
    // Graphic logic fires (rate set, timer expired), crumbling at last stage.
    t.set_is_crumbling(1);
    t.set_rate(5);
    t.set_timer(0, 0);
    set_build_frame_count_return(3); // last stage index 2
    t.set_stage(1); // Graphic_Logic increments to 2 == frames-1
    t.ai();
    assert_eq!(t.get_is_active(), 0);
    assert_eq!(rec().PoolFree_Calls, 1);
    assert_eq!(rec().MapZoneReset_Calls, 0); // TD AI has no Zone_Reset

    // Blossom tree: transformable type drives the spore cycle.
    record_reset();
    set_type(
        TerrainType_TERRAIN_BLOSSOMTREE1 as usize,
        TerrainType_TERRAIN_BLOSSOMTREE1,
        xy(1, 2),
        1,
        0,
        0,
        cnc_terrain_td::ArmorType_ARMOR_WOOD,
        10,
        0,
        1,
        b"BLOSSOM1",
    );
    set_normalize_delay_return(7);
    set_build_frame_count_return(3);
    let mut b = Terrain::new(TerrainType_TERRAIN_BLOSSOMTREE1, -1);
    b.set_coord(xy(256, 512));
    b.set_rate(0);
    // Not blossomed: Random_Picky(1,5000)==1 -> blossoming, stage 1, rate 7.
    set_irandom_return(1);
    b.ai();
    assert_eq!(b.get_is_blossoming(), 1);
    assert_eq!(b.get_stage(), 1);
    assert_eq!(b.get_rate(), 7);
    assert_eq!(rec().IRandom_LastMin, 1);
    assert_eq!(rec().IRandom_LastMax, 5000);
    // Blossoming at barnacle stage 22 -> barnacled, rate 0.
    b.set_rate(0);
    b.set_stage(22);
    b.ai();
    assert_eq!(b.get_is_barnacled(), 1);
    assert_eq!(b.get_rate(), 0);
    // Barnacled, not sporing: Random()==255 -> sporing, rate 7.
    set_random_return(255);
    b.set_rate(0);
    b.ai();
    assert_eq!(b.get_is_sporing(), 1);
    assert_eq!(b.get_rate(), 7);
    assert_eq!(rec().NormalizeDelay_Calls, 2);
    assert_eq!(rec().NormalizeDelay_LastDelay, 1);
    // Sporing at last frame: explosion, stage 30, Random()&1==0 keeps sporing.
    set_random_return(0);
    b.set_rate(0);
    b.set_stage(2);
    b.ai();
    let r = rec();
    assert_eq!(r.Explosion_Calls, 1);
    assert_eq!(r.Explosion_LastStrength, 5);
    assert_eq!(r.Explosion_LastWarhead, WarheadType_WARHEAD_SPORE as i32);
    assert_eq!(r.Explosion_SourceNull, 1);
    assert_eq!(r.Explosion_LastCoord, b.sort_y());
    assert_eq!(b.get_stage(), 30);
    assert_eq!(b.get_is_sporing(), 1);
}

#[test]
fn read_and_write_ini() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    assert_eq!(register_trigger(b"TRIG1"), 0);
    let mut buf = vec![0u8; 16384];
    let initial = "[TERRAIN]
300=TREE1,TRIG1
400=BADTYPE,None
";
    buf[..initial.len()].copy_from_slice(initial.as_bytes());
    cnc_terrain_td::read_ini(buf.as_mut_ptr() as *mut std::ffi::c_char);
    // Only the TREE1 entry creates an object (BADTYPE -> TERRAIN_NONE).
    let r = rec();
    assert_eq!(r.PoolAllocate_Calls, 1);
    assert_eq!(r.ProfileGet_Calls, 3); // entry list + 300 + 400
    assert_eq!(trigger_attach_count(0), 1);
    // Write: entries cleared; created object stays in limbo -> skipped.
    cnc_terrain_td::write_ini(buf.as_mut_ptr() as *mut std::ffi::c_char);
    let text = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        text,
        "[TERRAIN]
"
    );
    assert_eq!(rec().ProfileWrite_Calls, 2);
    // Fresh not-in-limbo object at cell 257 -> written with None trigger.
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_coord(xy(256, 512));
    t.set_is_in_limbo(0);
    cnc_terrain_td::write_ini(buf.as_mut_ptr() as *mut std::ffi::c_char);
    let text = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        text,
        "[TERRAIN]
257=TREE1,None
"
    );
    assert_eq!(rec().ProfileWrite_Calls, 3);
    let _ = &mut t;
}

#[test]
fn init_frees_all_and_destroy_limboes() {
    let _s = serial();
    record_reset();
    setup_tree_type();
    let mut t = Terrain::new(TerrainType_TERRAIN_TREE1, -1);
    t.set_is_in_limbo(0);
    t.set_coord(xy(256, 512));
    t.destroy();
    assert_eq!(rec().ObjectLimbo_Calls, 1);
    assert_eq!(rec().PoolFree_Calls, 1);
    unsafe { cnc_terrain_td::TerrainClass::Init() };
    assert_eq!(rec().PoolFreeAll_Calls, 1);
}
