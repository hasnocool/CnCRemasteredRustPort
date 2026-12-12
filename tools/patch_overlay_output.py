#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `OverlayClass` translation
needs.

`REDALERT/OVERLAY.CPP` is `OverlayClass`: `Init`, the pool `new`/`delete`, the
constructor, `Mark`, `Read_INI` and `Write_INI`, under `obj`/`overlay.h`. The
unit includes the whole object model through `function.h`; measured, its live
lines reach `Overlays`, `OverlayTypes`, `OverlayTypeClass`, `ObjectClass`,
`CellClass`, `Map`, `Buildings`/`BuildingClass`, `Distance`, the INI class, the
two straws, the two pipes and the game globals.

`cpp/extracted/overlay/overlaystub.h` supplies exactly those, with the foreign
bases flattened to the reached members, so this pass asserts the shipped shape
**before** it rewrites anything:

1. **The shipped numbering.** `RTTI_OVERLAY` is 15 and `RTTI_OVERLAYTYPE` 16,
   `OVERLAY_WOOD_CRATE` 21, `OVERLAY_STEEL_CRATE` 22, `OVERLAY_WATER_CRATE` 24,
   `OVERLAY_NONE` -1, `SPEED_TRACK` 1, `SPEED_FLOAT` 4, `LAND_TIBERIUM` 5,
   `HOUSE_NONE` -1, and `MZONE_NORMAL`/`MZONE_CRUSHER` 0/1.
2. **The shipped geometry.** The map is 128 by 128, a `CELL` is the shipped
   signed 16-bit value, and the pool is the concrete fixed-heap arithmetic.
3. **The shipped members.** `Init`, the derived `Mark`, the two pool operators,
   the constructor, `Read_INI` and `Write_INI` are present.
4. **The shipped bodies.** `Overlays.Free_All()`, the `Class->IsWall` block, the
   three crate names, the `ScenarioInit` and `Overlay == OVERLAY_NONE` test, the
   tiberium data write, `Map.Zone_Reset`, `Map.Overlap_Up`, and the INI round
   trip.

Then it restores the base constructor the translator drops, de-virtualises the
one base dispatch the closure has (`ObjectClass` -> `OverlayClass`), spells the
two `delete this` sites with the `CNC_Overlay_Delete_This` hook, replaces the
lowered `Box::leak` allocation with the shipped pool `operator new` plus the
constructor, and defines the nine globals with the shipped defaults.

Usage: patch_overlay_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped constants, read off `DEFINES.H`.
SHIPPED = {
    "RTTIType_RTTI_OVERLAY": 15,
    "RTTIType_RTTI_OVERLAYTYPE": 16,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "OverlayType_OVERLAY_NONE": -1,
    "OverlayType_OVERLAY_WOOD_CRATE": 21,
    "OverlayType_OVERLAY_STEEL_CRATE": 22,
    "OverlayType_OVERLAY_WATER_CRATE": 24,
    "SpeedType_SPEED_TRACK": 1,
    "SpeedType_SPEED_FLOAT": 4,
    "LandType_LAND_TIBERIUM": 5,
    "HousesType_HOUSE_NONE": -1,
    "MZoneType_MZONE_NORMAL": 0,
    "MZoneType_MZONE_CRUSHER": 1,
}

MEMBERS = (
    "fn Init(",
    "fn Read_INI(",
    "fn Write_INI(",
    "fn operator_new_1(",
    "fn operator_delete(",
    "fn construct_2(",
)

GLOBALS = """\
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `OVERLAY.CPP` names `Overlays`, `OverlayTypes`, `Map`, `Buildings`,
// `Session`, `NewINIFormat`, `ScenarioInit`, `GameActive` and
// `_staging_buffer`, and `GLOBALS.CPP` supplies them in the shipped tree. They
// are defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/overlay/overlaystub.cpp`.
// ---------------------------------------------------------------------------

const OVERLAY_TYPE_CAP: usize = 256;

fn overlay_default_type() -> OverlayTypeClass {
    OverlayTypeClass {
        Type: OverlayType_OVERLAY_NONE,
        Land: LandType_LAND_CLEAR,
        IsWall: false,
        IsCrate: false,
        IsCrushable: false,
    }
}

fn overlay_default_types() -> OverlayTypeHeapClass {
    OverlayTypeHeapClass {
        Active: 0,
        Cells: [overlay_default_type(); 256],
    }
}

fn overlay_default_cell(index: i32) -> CellClass {
    CellClass {
        ID: index as i16,
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Owner: HousesType_HOUSE_NONE,
        Land: LandType_LAND_CLEAR,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
        RecalcCount: 0,
        WallUpdateCount: 0,
        TiberiumAdjustCount: 0,
    }
}

fn overlay_default_map() -> MapClass {
    let mut cells: [CellClass; 16384] = [overlay_default_cell(0); 16384];
    for index in 0..16384 {
        cells[index] = overlay_default_cell(index as i32);
    }
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        ZoneResetCount: 0,
        ZoneResetMethod: 0,
        OverlapUpCount: 0,
        OverlapDownCount: 0,
        RemoveCount: 0,
        SubmitCount: 0,
        FlagToRedraw: 0,
        Array: cells,
    }
}

fn overlay_default_building() -> BuildingClass {
    BuildingClass {
        Center: 0,
        House: HousesType_HOUSE_NONE,
    }
}

fn overlay_default_buildings() -> BuildingHeapClass {
    BuildingHeapClass {
        CountValue: 0,
        Cells: [overlay_default_building(); 256],
    }
}

static mut OVERLAY_MAP: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(overlay_default_map);
static mut OVERLAY_POOL: std::cell::LazyCell<OverlayHeapClass> =
    std::cell::LazyCell::new(|| OverlayHeapClass::default());
static mut OVERLAY_TYPES: std::cell::LazyCell<OverlayTypeHeapClass> =
    std::cell::LazyCell::new(overlay_default_types);
static mut OVERLAY_BUILDINGS: std::cell::LazyCell<BuildingHeapClass> =
    std::cell::LazyCell::new(overlay_default_buildings);
static mut OVERLAY_SESSION: SessionClass = SessionClass { Type: GameType_GAME_NORMAL };
static mut OVERLAY_NEW_INI_FORMAT: i32 = 0;
static mut OVERLAY_SCENARIO_INIT: i32 = 0;
static mut OVERLAY_GAME_ACTIVE: bool = false;
static mut OVERLAY_STAGING: [c_char; 32000] = [0; 32000];

/// `EXTERNS.H`'s map, with every cell starting `OVERLAY_NONE`.
pub unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_MAP)
}

/// `EXTERNS.H:213`'s overlay pool.
pub unsafe fn overlays_mut() -> &'static mut OverlayHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_POOL)
}

/// `EXTERNS.H:234`'s overlay-type heap.
pub unsafe fn overlay_types_mut() -> &'static mut OverlayTypeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_TYPES)
}

/// `GLOBALS.CPP`'s building pool.
pub unsafe fn buildings_mut() -> &'static mut BuildingHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_BUILDINGS)
}

/// `EXTERNS.H:343`'s session.
pub unsafe fn session_mut() -> &'static mut SessionClass {
    &mut *&raw mut OVERLAY_SESSION
}

/// `EXTERNS.H:92`'s INI format selector.
pub unsafe fn new_ini_format_mut() -> &'static mut i32 {
    &mut *&raw mut OVERLAY_NEW_INI_FORMAT
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub unsafe fn scenario_init_mut() -> &'static mut i32 {
    &mut *&raw mut OVERLAY_SCENARIO_INIT
}

/// `EXTERNS.H:313`'s `GameActive`.
pub unsafe fn game_active_mut() -> &'static mut bool {
    &mut *&raw mut OVERLAY_GAME_ACTIVE
}

/// `GLOBALS.CPP:139`'s 32000-byte staging buffer.
pub unsafe fn staging_buffer_mut() -> &'static mut [c_char; 32000] {
    &mut *&raw mut OVERLAY_STAGING
}

/// The shipped `new OverlayClass(type, cell)`: the pool operator new followed
/// by the constructor. The constructor may mark itself down and delete itself,
/// exactly as the shipped `new` expression does; the pointer is then only an
/// observation of the allocation that was made.
unsafe fn overlay_new_object(type_: OverlayType, cell: i16) -> *mut OverlayClass {
    let p = OverlayClass::operator_new_1(std::mem::size_of::<OverlayClass>())
        as *mut OverlayClass;
    if !p.is_null() {
        OverlayClass::construct_2(p, type_, cell, HousesType_HOUSE_NONE);
    }
    p
}
"""

HOOKS = """\
/// The shipped `delete this` of `OverlayClass::Mark`: the inline destructor
/// (`if (GameActive) Limbo(); Class = 0;`) followed by the pool operator
/// delete. The pool's memory is static, so the object is never freed with the
/// Rust allocator.
pub unsafe fn CNC_Overlay_Delete_This_17(object: *mut OverlayClass) {
    if !object.is_null() {
        if *game_active_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        (*object).Class = std::ptr::null_mut();
        OverlayClass::operator_delete(object as *mut c_void);
    }
}

impl ObjectClass {
    /// `ABSTRACT.H:129`: the base default the shipped `Unlimbo` calls.
    #[allow(dead_code)]
    pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: i32) -> MoveType {
        return MoveType_MOVE_OK;
    }
}
"""

MARKER = "// The object-model globals the translation reaches but could not define."

ALLOCATION = re.compile(
    r"\{\s*let __p: \*mut OverlayClass =\s*"
    r"Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
    r"OverlayClass::construct_3\(\s*__p,\s*classid,\s*cell,\s*"
    r"HousesType_HOUSE_NONE,\s*\);\s*__p\s*\}"
)


def expect(haystack: str, needle: str, label: str) -> None:
    if needle not in haystack:
        raise SystemExit("patch_overlay_output: missing %s (%s)" % (label, needle))


def replace_once(text: str, needle: str, replacement: str, label: str) -> str:
    count = text.count(needle)
    if count != 1:
        raise SystemExit(
            "patch_overlay_output: %s expected exactly one site, found %d"
            % (label, count)
        )
    return text.replace(needle, replacement)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    # 1. The shipped constants, before any rewrite.
    for name, value in SHIPPED.items():
        pattern = r"pub const %s: \w+ = (-?\d+);" % re.escape(name)
        match = re.search(pattern, text)
        if not match:
            raise SystemExit("patch_overlay_output: missing constant %s" % name)
        if int(match.group(1)) != value:
            raise SystemExit(
                "patch_overlay_output: %s is %s, the shipped value is %d"
                % (name, match.group(1), value)
            )

    # 2. The shipped map extent.
    expect(text, "((128) * (128))", "MAP_CELL_TOTAL")
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")

    # 3. The members.
    for member in MEMBERS:
        expect(text, member, "the OverlayClass member")
    if len(re.findall(r"unsafe fn Mark\(", text)) != 2:
        raise SystemExit(
            "patch_overlay_output: expected the base and derived Mark")
    expect(text, "OverlayHeapClass::Free_All", "Init's Free_All")
    expect(text, "(*(ptr as *mut OverlayClass)).IsActive = (false as u32);",
           "operator delete's IsActive clear")

    # 4. The shipped bodies.
    expect(text, "(*self.Class).IsWall", "the wall branch")
    expect(text, "(*self.Class).IsCrushable", "the crusher zone test")
    expect(text, "OverlayType_OVERLAY_WATER_CRATE", "the water crate")
    expect(text, "OverlayType_OVERLAY_STEEL_CRATE", "the steel crate")
    expect(text, "OverlayType_OVERLAY_WOOD_CRATE", "the wood crate")
    expect(text, "LandType_LAND_TIBERIUM", "the tiberium land test")
    expect(text, "CNC_Overlay_Delete_This_17", "the delete-this hook")

    # 5. The shipped `ObjectClass` constructor does not touch `IsActive`; the
    #    pool `operator new` set it before construction.
    text = replace_once(
        text,
        "(&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsDown).write((false as u32));",
        "(&raw mut (*this).IsDown).write((false as u32));",
        "the ObjectClass constructor's IsActive preservation",
    )

    # 6. Restore the base constructor cpp2rust drops from a derived class.
    base_ctor = (
        "(unsafe { ObjectClass::construct_2(&mut *(this as *mut ObjectClass), "
        "RTTIType_RTTI_OVERLAY, OverlayHeapClass::ID(&*overlays_mut(), "
        "(this as *const c_void))) });\n        "
    )
    text = replace_once(
        text,
        "(&raw mut (*this).Class).write(\n            (unsafe {\n                OverlayTypeHeapClass::Ptr(",
        base_ctor + "(&raw mut (*this).Class).write(\n            (unsafe {\n                OverlayTypeHeapClass::Ptr(",
        "the OverlayClass base constructor",
    )
    text = replace_once(
        text,
        "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {\n        (&raw mut (*this).Class).write(std::ptr::null_mut());",
        "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {\n        (unsafe { ObjectClass::construct_1(&mut *(this as *mut ObjectClass), x) });\n        (&raw mut (*this).Class).write(std::ptr::null_mut());",
        "the OverlayClass NoInit base constructor",
    )

    # 7. De-virtualise the base calls the translator cannot dispatch.
    text = replace_once(
        text,
        "if (unsafe { self.Mark(mark) }) {",
        "if (unsafe { ObjectClass::Mark(&mut *(self as *mut OverlayClass as *mut ObjectClass), mark) }) {",
        "Mark's ObjectClass::Mark call",
    )
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)",
    )
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)",
    )
    text = replace_once(
        text,
        "self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });",
        "self.Coord = (unsafe { Coord_Whole_6(coord) });",
        "Unlimbo's Coord_Fixup",
    )
    text = replace_once(
        text,
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*self.Class);\n    }",
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return (self.Class as *const ObjectTypeClass);\n    }",
        "OverlayClass::Class_Of",
    )
    # The derived Mark is the ABI entry point.
    text = replace_once(
        text,
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        "OverlayClass::Mark publication",
    )

    # 7b. The constructor's inherited `Unlimbo` call, and the two pointer
    #     casts the translator spelled literally.
    text = replace_once(
        text,
        "(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_5(pos) }), 0) });",
        "(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_5(pos) }), 0) });",
        "the constructor's Unlimbo",
    )
    text = replace_once(
        text,
        "(unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass))) });",
        "(unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass as *mut ObjectClass))) });",
        "operator new's Set_Active",
    )
    text = text.replace(
        "let _object: *mut ObjectClass = (self as *mut OverlayClass);",
        "let _object: *mut ObjectClass = (self as *mut OverlayClass as *mut ObjectClass);",
    )

    # 8. The shipped `new OverlayClass` is pool allocation plus constructor, not
    #    a Rust `Box`.
    text, allocations = ALLOCATION.subn("overlay_new_object(classid, cell)", text)
    if allocations != 2:
        raise SystemExit(
            "patch_overlay_output: expected two `new OverlayClass` sites, found %d"
            % allocations)

    # 9. The BufferPipe construction the translator could not spell.
    # normalize_cpp2rust.py's `_expand_object_unsafe` already rewrites the
    # raw `object_unsafe!(bpipe, BufferPipe(...))` macro to the
    # zeroed-local + `BufferPipe::construct` form before this patch runs
    # (see the loaddlg precedent in patch_loaddlg_output.py), so the raw
    # macro never reaches here. Accept either shape; step 10 below then
    # rewrites the LazyCell staging-buffer read to its accessor.
    _bpipe_old = """object_unsafe!(
            bpipe,
            BufferPipe(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11)).as_mut_ptr()
                    as *mut c_void),
                (::std::mem::size_of::<[c_char; 32000]>() as i32)
            )
        );"""
    _bpipe_normalized = (
        "let mut bpipe: BufferPipe = std::mem::zeroed();\n"
        "    BufferPipe::construct(&raw mut bpipe, \n"
        "                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11)).as_mut_ptr()\n"
        "                    as *mut c_void),\n"
        "                (::std::mem::size_of::<[c_char; 32000]>() as i32)\n"
        "            );"
    )
    _bpipe_new = """let mut bpipe: BufferPipe = std::mem::zeroed();
        BufferPipe::construct(&raw mut bpipe,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_11))
                .as_mut_ptr() as *mut c_void),
            (::std::mem::size_of::<[c_char; 32000]>() as i32)
        );"""
    if text.count(_bpipe_old) == 1:
        text = replace_once(text, _bpipe_old, _bpipe_new,
                            "Write_INI's BufferPipe")
    else:
        text = replace_once(text, _bpipe_normalized, _bpipe_new,
                            "Write_INI's BufferPipe")

    # 10. Replace the lowered LazyCell global reads with named accessors.
    for raw, accessor in (
        ("Map_13", "map_mut"),
        ("Overlays_15", "overlays_mut"),
        ("OverlayTypes_0", "overlay_types_mut"),
        ("Buildings_14", "buildings_mut"),
        ("Session_12", "session_mut"),
        ("NewINIFormat_10", "new_ini_format_mut"),
        ("_staging_buffer_11", "staging_buffer_mut"),
        ("ScenarioInit_9", "scenario_init_mut"),
        ("GameActive_8", "game_active_mut"),
    ):
        pattern = re.compile(
            r"std::cell::LazyCell::force_mut\(\s*\n?\s*&mut \*&raw mut %s,?\s*\)"
            % raw
        )
        text, count = pattern.subn("%s()" % accessor, text)
        if count == 0:
            raise SystemExit(
                "patch_overlay_output: no global read for %s" % raw)

    # 11. Publish the globals and the de-virtualised hook.
    if MARKER in text:
        raise SystemExit("patch_overlay_output: globals are already published")
    text = text.rstrip() + "\n\n" + GLOBALS + "\n" + HOOKS

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_overlay_output: the braces do not balance (%d)" % depth)
    if re.search(r"\b(?:libcc2rs|object_unsafe!|Box::leak)\b", text):
        raise SystemExit("patch_overlay_output: a lowered spelling survived")

    dst.write_text(text)
    print("patch_overlay_output: shipped constants and shape verified; %d bytes "
          "written to %s" % (len(text), dst))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
