#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``TerrainClass`` translation.

Asserts the generated shape, then:
1. restores the StageClass fields the flattener dropped from `TerrainClass`
   (Stage/Rate/TimerStarted/TimerDelay, matching `ObjectClass` order) and
   the shipped base initialisation in `construct`
   (`ObjectClass(RTTI_TERRAIN, Terrains.ID(this))`:
   Coord=0xFFFFFFFF, IsInLimbo=true, Strength=255, IsActive untouched so the
   pool `operator new`'s Set_Active survives);
2. casts flattened base pointers at `ObjectClass::`/`StageClass::` sites;
3. routes `delete this` (lowered to a Box drop) to the shipped
   `operator delete`, and `new TerrainClass` in `Read_INI` (lowered to a
   Box leak) to the pool `operator_new_1`;
4. routes every stub global/hook (Terrains pool, Map, Rule, Scen, Frame,
   Debug_Map, IsTheaterShape, TerrainTypes, As_Coord, map cells, anims,
   draw shape, INI) onto `crate::rec_*` impls added here, mirroring
   `terrainstub.cpp`;
5. restores the shipped destructor body (`GameActive && Class -> Limbo`)
   as `destroy`, which the translator drops;
6. publishes the TerrainClass methods for the wrapper.

Usage: patch_terrain_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_INIT = """        // Shipped TD base initialisation restored: `ObjectClass()` over
        // `StageClass` defaults (OBJECT.CPP:292-303): Coord=0xFFFFFFFF,
        // IsInLimbo=true, Strength=255 (ctor body overwrites), Height=0,
        // Trigger=0. IsActive untouched (pool Set_Active survives).
        (&raw mut (*this).Stage).write(0_u32);
        (&raw mut (*this).Rate).write(0_i32);
        (&raw mut (*this).TimerStarted).write(crate::rec_frame());
        (&raw mut (*this).TimerDelay).write(0_i32);  // cnc_long pin: long -> i32
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
"""

CONSTRUCT_0 = """
    pub unsafe fn construct_0(this: *mut Self) {
        // Shipped TD default ctor (TERRAIN.CPP): Class(0), flags false,
        // Strength=0, over the restored ObjectClass() base init.
        (__BASE_INIT__)
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsOnFire).write(0_u32);
        (&raw mut (*this).IsCrumbling).write(0_u32);
        (&raw mut (*this).IsBlossoming).write(0_u32);
        (&raw mut (*this).IsBarnacled).write(0_u32);
        (&raw mut (*this).IsSporing).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).IsOnFire = (false as u32);
        (*this).IsCrumbling = (false as u32);
        (*this).IsBlossoming = (false as u32);
        (*this).IsBarnacled = (false as u32);
        (*this).IsSporing = (false as u32);
        (*this).Strength = 0_i16;
    }
"""

POOL_IMPL = """
impl TerrainPool {
    pub unsafe fn ID(this: *mut Self, ptr: *const TerrainClass) -> i32 {
        crate::rec_pool_id(ptr)
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        crate::rec_pool_allocate()
    }
    pub unsafe fn Free(this: *mut Self, ptr: *mut TerrainClass) {
        crate::rec_pool_free(ptr)
    }
    pub unsafe fn Free_All(this: *mut Self) {
        crate::rec_pool_free_all()
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        16
    }
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *mut TerrainClass {
        crate::rec_pool_ptr(index)
    }
}
"""

MAP_IMPL = """
impl MapClass {
    pub unsafe fn Pick_Up(this: *mut Self, cell: i16, object: *mut ObjectClass) {
        crate::rec_map_pick_up(cell, object)
    }
    pub unsafe fn Place_Down(this: *mut Self, cell: i16, object: *mut ObjectClass) {
        crate::rec_map_place_down(cell, object)
    }
    pub unsafe fn Refresh_Cells(this: *mut Self, cell: i16, list: *const i16) {
        crate::rec_map_refresh_cells(cell, list)
    }
    pub unsafe fn Zone_Reset(this: *mut Self, flags: i32) {
        crate::rec_map_zone_reset(flags)
    }
}
"""

OBJECT_IMPL = """
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mark: MarkType) -> bool {
        crate::rec_object_mark(mark)
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        crate::rec_object_limbo()
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, dir: DirType) -> bool {
        crate::rec_object_unlimbo(coord, dir)
    }
    pub unsafe fn AI(this: *mut Self) {
        crate::rec_object_ai()
    }
    pub unsafe fn Detach_All(this: *mut Self) {
        crate::rec_object_detach_all()
    }
    pub unsafe fn Take_Damage(this: *mut Self, damage: *mut i32, distance: i32,
        warhead: WarheadType, source: *mut TechnoClass) -> ResultType {
        crate::rec_object_take_damage(damage, distance, warhead, source)
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        crate::rec_get_image_data()
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        crate::rec_is_selected()
    }
    pub unsafe fn Overlap_List(this: *const Self, refresh: bool) -> *const i16 {
        crate::rec_overlap_list()
    }
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        crate::rec_occupy_list()
    }
}
"""

CELL_IMPL = """
impl CellClass {
    pub unsafe fn Is_Clear_To_Build_1(this: *mut Self) -> bool {
        crate::rec_cell_clear()
    }
    pub unsafe fn Is_Clear_To_Build_2(this: *mut Self, speed: SpeedType) -> bool {
        crate::rec_cell_clear_float(speed)
    }
    pub unsafe fn Is_Generally_Clear(this: *mut Self) -> bool {
        crate::rec_cell_generally_clear()
    }
    pub unsafe fn Spread_Tiberium(this: *mut Self, flag: bool) {
        crate::rec_cell_spread(this, flag)
    }
}
"""

ANIM_IMPL = """
impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, type_: AnimType, coord: u32) {
        (&raw mut (*this).Type).write(type_ as i32);
        (&raw mut (*this).Coord).write(coord);
        (&raw mut (*this).Duration).write(-1_i32);
        crate::rec_anim_construct(type_ as i32, coord, -1);
    }
    pub unsafe fn construct_2(this: *mut Self, type_: AnimType, coord: u32, duration: i32) {
        (&raw mut (*this).Type).write(type_ as i32);
        (&raw mut (*this).Coord).write(coord);
        (&raw mut (*this).Duration).write(duration);
        crate::rec_anim_construct(type_ as i32, coord, duration);
    }
    pub unsafe fn Attach_To(this: *mut Self, terrain: *mut TerrainClass) {
        crate::rec_anim_attach((*this).Type);
    }
}
"""

OPTIONS_IMPL = """
impl OptionsStub {
    pub unsafe fn Normalize_Delay(this: *mut Self, delay: i32) -> i32 {
        crate::rec_normalize_delay(delay)
    }
}
"""

TYPE_TABLE_IMPL = """
impl TerrainTypeTable {
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *const TerrainTypeClass {
        crate::rec_type_ptr(index)
    }
}
"""

DESTROY = """
    pub unsafe fn destroy(this: *mut Self) {
        // `TerrainClass::~TerrainClass`: if (GameActive && Class) Limbo();
        if crate::rec_game_active() && !((*this).Class).is_null() {
            (unsafe { TerrainClass::Limbo(&mut *this) });
        }
    }
"""


def fields_of(text, name):
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return re.findall(r"\n\s*(?:pub )?(\w+)\s*:", text[start:end])


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if text.count("pub struct TerrainClass {") != 1:
        raise SystemExit("patch_terrain_td: TerrainClass struct missing/duplicated")
    for needle in ("pub const TerrainType_TERRAIN_BLOSSOMTREE1:",
                   "pub const WarheadType_WARHEAD_FIRE:",
                   "pub const ResultType_RESULT_DESTROYED:",
                   "pub const ArmorType_ARMOR_WOOD:"):
        if needle not in text:
            raise SystemExit("patch_terrain_td: enum pin missing: %s" % needle)
    if "pub unsafe fn construct_1(this: *mut Self, mut type_: TerrainType, mut cell: i16)" not in text:
        raise SystemExit("patch_terrain_td: construct shape changed")

    # 1. Stage fields + base init. cnc_long pin: normalised output now
    # carries the StageClass fields itself (TimerStarted/TimerDelay i32);
    # assert that head instead of inserting the fields.
    old_struct = ("pub struct TerrainClass {\n    pub Stage: u32,\n    pub Rate: i32,\n"
        "    pub TimerStarted: i32,\n    pub TimerDelay: i32,\n\n    pub ID: i32,")
    if old_struct not in text:
        raise SystemExit("patch_terrain_td: TerrainClass head changed")
    anchor = "pub unsafe fn construct_1(this: *mut Self, mut type_: TerrainType, mut cell: i16) {\n"
    text = text.replace(anchor, anchor + BASE_INIT, 1)
    construct_0 = CONSTRUCT_0.replace("(__BASE_INIT__)", BASE_INIT.rstrip())
    text = text.replace(anchor, construct_0 + anchor, 1)

    # 2. Base pointer casts.
    text, n1 = re.subn(r"ObjectClass::(\w+)\(\s*\(self as \*mut TerrainClass\)",
                       r"ObjectClass::\1(((self as *mut TerrainClass) as *mut ObjectClass)", text)
    text, n2 = re.subn(r"ObjectClass::(\w+)\(\s*\(self as \*const TerrainClass\)",
                       r"ObjectClass::\1(((self as *const TerrainClass) as *const ObjectClass)", text)
    text, n3 = re.subn(r"StageClass::(\w+)\(\s*\(self as \*mut TerrainClass\)",
                       r"StageClass::\1(((self as *mut TerrainClass) as *mut StageClass)", text)
    text, n4 = re.subn(r"StageClass::(\w+)\(\s*\(self as \*const TerrainClass\)",
                       r"StageClass::\1(((self as *const TerrainClass) as *const StageClass)", text)
    if min(n1, n2, n3) == 0:
        raise SystemExit("patch_terrain_td: cast sites missing (%d %d %d %d)" % (n1, n2, n3, n4))
    text = text.replace("StageClass::Set_Rate(this, 0)",
                        "StageClass::Set_Rate((this as *mut StageClass), 0)")
    text = text.replace("StageClass::Set_Rate(this, 2)",
                        "StageClass::Set_Rate((this as *mut StageClass), 2)")
    text = text.replace("StageClass::Set_Stage(this, 0)",
                        "StageClass::Set_Stage((this as *mut StageClass), 0)")
    text = text.replace("return &(*self.Class);",
                        "self.Class as *const ObjectTypeClass")
    text = text.replace("ObjectClass::Set_Active(&raw mut (*(ptr as *mut TerrainClass)))",
                        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut TerrainClass)) as *mut ObjectClass)")
    text = text.replace("ObjectClass::As_Target(((self as *mut TerrainClass) as *mut ObjectClass))",
                        "ObjectClass::As_Target(((self as *mut TerrainClass) as *mut ObjectClass))")

    # Map Pick_Up/Place_Down object argument type.
    text = text.replace("(self as *mut TerrainClass),\n                            )",
                        "((self as *mut TerrainClass) as *mut ObjectClass),\n                            )")

    # Init: `new TerrainClass()` (pool) + construct_0, VTable read routed
    # to the recorder (the shipped offset read over stub AbstractClass).
    init_pat = re.compile(
        r"ptr = \{\s*let mut __p: \*mut TerrainClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*__p\s*\};")
    init_repl = ("ptr = {\n"
                 "            let __p: *mut TerrainClass =\n"
                 "                TerrainClass::operator_new(std::mem::size_of::<TerrainClass>()) as *mut TerrainClass;\n"
                 "            if !__p.is_null() {\n"
                 "                TerrainClass::construct_0(__p);\n"
                 "            }\n"
                 "            __p\n"
                 "        };")
    text, ninit = init_pat.subn(init_repl, text)
    if ninit != 1:
        raise SystemExit("patch_terrain_td: Init new site missing (%d)" % ninit)
    vtable_pat = re.compile(
        r"\(\*VTable_27_get_mut\(\)\) =\s*\(\*\(\(\(ptr as \*mut c_char\)[^;]*?;", re.S)
    text, nvt = vtable_pat.subn("(*VTable_27_get_mut()) = crate::rec_vtable_value();", text)
    if nvt != 1:
        raise SystemExit("patch_terrain_td: VTable read missing (%d)" % nvt)

    # 3. delete this -> operator delete; new TerrainClass -> pool new.
    del_pat = re.compile(
        r"\{\s*let mut __p = (?P<expr>[^;]+);\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}\s*\};",
        re.S)
    def del_repl(m):
        expr = m.group("expr").strip()
        return ("{ TerrainClass::destroy((%s) as *mut TerrainClass); "
                "TerrainClass::operator_delete((%s) as *mut c_void); }" % (expr, expr))
    text, ndel = del_pat.subn(del_repl, text)
    if ndel != 3:
        raise SystemExit("patch_terrain_td: expected 3 delete-this sites, got %d" % ndel)

    new_pat = re.compile(
        r"tptr = \{\s*let mut __p: \*mut TerrainClass =\s*Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
        r"TerrainClass::construct_2\(__p, terrain, cell\);\s*__p\s*\};")
    new_repl = ("tptr = {\n"
                "                            let __p: *mut TerrainClass =\n"
                "                                TerrainClass::operator_new(std::mem::size_of::<TerrainClass>()) as *mut TerrainClass;\n"
                "                            if !__p.is_null() {\n"
                "                                TerrainClass::construct_1(__p, terrain, cell);\n"
                "                            }\n"
                "                            __p\n"
                "                        };")
    text, nnew = new_pat.subn(new_repl, text)
    if nnew != 1:
        raise SystemExit("patch_terrain_td: Read_INI new site missing (%d)" % nnew)

    # Write_INI %s args -> CrtArg::Str.
    if "((*(*terrain).Class).IniName.as_ptr()).into()" not in text:
        raise SystemExit("patch_terrain_td: IniName sprintf arg missing")
    text = text.replace("((*(*terrain).Class).IniName.as_ptr()).into()",
                        "CrtArg::Str(((*(*terrain).Class).IniName.as_ptr()))")
    trig_open = "(if !((*terrain).Trigger).is_null() {"
    if trig_open not in text:
        raise SystemExit("patch_terrain_td: trigger sprintf arg missing")
    text = text.replace(trig_open, "CrtArg::Str(" + trig_open, 1)
    close_old = "c\"None\".as_ptr()\n                                })\n                                .into(),"
    if close_old not in text:
        raise SystemExit("patch_terrain_td: trigger sprintf close missing")
    text = text.replace(close_old, "c\"None\".as_ptr()\n                                })),", 1)

    # 4. Global/hook routing.
    lazy = r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut (\w+),?\s*\)\)"
    def lazy_repl(m):
        name = m.group(1)
        if name.startswith("Frame"):
            return "(crate::rec_frame())"
        if name.startswith("Debug_Map"):
            return "(crate::rec_debug_map())"
        if name.startswith("IsTheaterShape"):
            return "crate::IS_THTheaterShape_PLACEHOLDER"
        if name.startswith("Terrains"):
            return "(*crate::terrains_ptr())"
        if name.startswith("Map_"):
            return "(*crate::map_ptr())"
        if name.startswith("TerrainTypes"):
            return "(*crate::terrain_types_ptr())"
        if name.startswith("Rule"):
            return "(*crate::rule_ptr())"
        if name.startswith("Scen"):
            return "(*crate::scen_ptr())"
        if name.startswith("Options"):
            return "(*crate::options_ptr())"
        if name.startswith("ShapeBufferSize"):
            return "(crate::rec_shape_buffer_size())"
        raise SystemExit("patch_terrain_td: unrouted global `%s`" % name)
    text = re.sub(lazy, lazy_repl, text)
    # IsTheaterShape assignments need setter form.
    text = text.replace("crate::IS_THTheaterShape_PLACEHOLDER = true;", "crate::set_theater_shape(true);")
    text = text.replace("crate::IS_THTheaterShape_PLACEHOLDER = false;", "crate::set_theater_shape(false);")
    if "IS_THTheaterShape_PLACEHOLDER" in text:
        raise SystemExit("patch_terrain_td: theater shape routing incomplete")

    hooks = (
        ("CNC_Terrain_Map_Cell_18", "crate::rec_map_cell"),
        ("As_Coord_", None),
        ("Shorten_Attached_Anims_29", "crate::rec_shorten_anims"),
        ("CC_Draw_Shape_28", "crate::rec_draw_shape"),
        ("Get_Build_Frame_Count_30", "crate::rec_build_frame_count"),
        ("Explosion_Damage_31", "crate::rec_explosion_damage"),
        ("Random_32", "crate::rec_random"),
        ("IRandom_26", "crate::rec_irandom"),
        ("WWGetPrivateProfileString_33", "crate::rec_profile_get"),
        ("WWWritePrivateProfileString_36", "crate::rec_profile_write"),
        ("strtok_35", "crate::rec_strtok"),
        ("TerrainTypeClass::As_Reference", "crate::rec_type_as_reference"),
        ("TerrainTypeClass::From_Name", "crate::rec_type_from_name"),
        ("TriggerClass::As_Pointer", "crate::rec_trigger_as_pointer"),
        ("TriggerClass::Get_Name", "crate::rec_trigger_get_name"),
    )
    text, nov = re.subn(r"TerrainTypeClass::Overlap_List\(&raw const \(\*self\.Class\)\)", "crate::rec_overlap_list()", text)
    text, noc = re.subn(r"TerrainTypeClass::Occupy_List\(&raw const \(\*self\.Class\)\)", "crate::rec_occupy_list()", text)
    if nov == 0 or noc == 0:
        raise SystemExit("patch_terrain_td: Class list hooks missing (%d %d)" % (nov, noc))
    for old, new in hooks:
        if old == "As_Coord_":
            text, n = re.subn(r"As_Coord_\d+", "crate::rec_as_coord", text)
            if n == 0:
                raise SystemExit("patch_terrain_td: As_Coord hook missing")
        else:
            if old not in text:
                raise SystemExit("patch_terrain_td: hook `%s` missing" % old)
            text = text.replace(old, new)

    # Recorder impl blocks appended after the TerrainClass impl closes:
    # insert before `pub unsafe fn __cpp2rust_init_globals`.
    tail_anchor = "pub unsafe fn __cpp2rust_init_globals() {"
    if tail_anchor not in text:
        raise SystemExit("patch_terrain_td: init_globals anchor missing")
    impls = POOL_IMPL + MAP_IMPL + OBJECT_IMPL + CELL_IMPL + ANIM_IMPL + OPTIONS_IMPL + TYPE_TABLE_IMPL
    text = text.replace(tail_anchor, impls + "\n" + tail_anchor, 1)

    # 5. Destructor body.
    anchor2 = "pub unsafe fn to_TerrainType(this: *const Self) -> TerrainType {"
    if anchor2 not in text:
        raise SystemExit("patch_terrain_td: to_TerrainType anchor missing")
    text = text.replace(anchor2, DESTROY + anchor2, 1)

    # Private shipped fields the wrapper must preset.
    text = text.replace("\n    IsOnFire: u32,", "\n    pub IsOnFire: u32,")
    text = text.replace("\n    IsCrumbling: u32,", "\n    pub IsCrumbling: u32,")
    text = text.replace("\n    IsBlossoming: u32,", "\n    pub IsBlossoming: u32,")
    text = text.replace("\n    IsBarnacled: u32,", "\n    pub IsBarnacled: u32,")
    text = text.replace("\n    IsSporing: u32,", "\n    pub IsSporing: u32,")

    # 6. Publish methods.
    for name in ("Take_Damage", "Mark", "Draw_It", "Can_Enter_Cell", "Catch_Fire",
                 "Fire_Out", "AI", "Unlimbo", "Limbo", "Center_Coord", "Target_Coord",
                 "Sort_Y", "As_Target"):
        old = "\nunsafe fn %s(" % name
        if old not in text:
            raise SystemExit("patch_terrain_td: method `%s` missing" % name)
        text = text.replace(old, "\npub unsafe fn %s(" % name)

    dst.write_text(text)
    print("patch_terrain_td: ok")


if __name__ == "__main__":
    main()
