#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `SmudgeClass` translation needs.

`REDALERT/SMUDGE.CPP` is `SmudgeClass`: `Init`, `Mark`, `Disown`, the two INI
members, the pool `new`/`delete` and the constructor. It includes `function.h`,
the umbrella that pulls in the whole object model; measured, its 140 own live
lines reach only the names `cpp/extracted/smudge/smudgestub.h` supplies, with
the foreign bases flattened to the reached members.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The shipped numbering.** `RTTI_SMUDGE` is 17 and `RTTI_SMUDGETYPE` 18
   (`DEFINES.H:439-440`), `MARK_UP`/`MARK_DOWN` are 0/1
   (`DEFINES.H:3000-3007`), `SPEED_TRACK` is 1 (`DEFINES.H:3139`),
   `SMUDGE_NONE` is -1 and `SMUDGE_COUNT` 15 with `SMUDGE_BIB1` 12
   (`DEFINES.H:2216-2236`), `HOUSE_NONE` is -1 (`DEFINES.H:1172`), and
   `OVERLAY_NONE` is -1 (`DEFINES.H:1523`).
2. **The shipped geometry.** `MAP_CELL_W`/`MAP_CELL_H` are 128
   (`DEFINES.H:514-516`); a cell is 256 leptons (`DISPLAY.H:44-52`); the map
   array is 16384 cells; `Smudges`' `Mark` loop advances `h*MAP_CELL_W + w`.
3. **The shipped members.** `Init`, `Mark`, `Disown`, `Read_INI`, `Write_INI`,
   both pool operators and the constructor are present.

Then it fixes the four things cpp2rust could not express:

1. **The base's fields.** `SmudgeTypeClass`'s `ObjectTypeClass` prefix
   (`RTTI`, `ID`, `IniName`, `FullName`, `IsSentient`, `IsFootprint`) is
   hoisted to the front of the Rust struct -- cpp2rust drops a base class's
   data members, and the unit reads `IniName` and writes the flags. The order
   is the C++ offset-zero prefix, so the `Class_Of` cast is sound.
2. **The base constructors.** cpp2rust drops the derived constructor's chained
   base call; `SmudgeClass`'s two constructors get their `ObjectClass` call
   back. The 3-argument one passes `Smudges.ID(this)`, exactly as the shipped
   member-init list does.
3. **The single-derivative de-virtualisation.** This closure has exactly one
   concrete object, so the base `Mark`/`Unlimbo`/`Limbo` dispatch sites route
   at `SmudgeClass`, and the base `Class_Of` reads that object's `Class`
   pointer. The unit's own `ObjectClass::Mark(mark)` call is qualified so it is
   the base body rather than a recursive call to the derived `Mark` cpp2rust
   emitted for it.
4. **The pool's `new`/`delete`.** `Read_INI`'s `new SmudgeClass(...)` is
   lowered as a leaking `Box::new` and a call to a constructor numbering that
   does not exist; it is spelled as the shipped pool `operator new` followed by
   the constructor, so `Smudges.ID(this)` names a real slot. The two
   `delete this` sites were pre-passed to `CNC_Smudge_Delete_This`, which is
   published here (destructor's reached body, then the pool operator delete).

Finally it publishes the six globals the translation reaches but could not
define (`Map`, `Smudges`, `SmudgeTypes`, `OverlayTypeRef`, `GameActive`,
`SmudgeStrtokState`) with the shipped defaults, plus the accessors
`rust/cnc_smudge/src/lib.rs` drives the same world through.

Usage: patch_smudge_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped constants, read off `DEFINES.H` / `DISPLAY.H`.
SHIPPED = {
    "RTTIType_RTTI_SMUDGE": 17,
    "RTTIType_RTTI_SMUDGETYPE": 18,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "SpeedType_SPEED_TRACK": 1,
    "SmudgeType_SMUDGE_NONE": -1,
    "SmudgeType_SMUDGE_CRATER1": 0,
    "SmudgeType_SMUDGE_BIB1": 12,
    "SmudgeType_SMUDGE_COUNT": 15,
    "HousesType_HOUSE_NONE": -1,
    "OverlayType_OVERLAY_NONE": -1,
    "OverlayType_OVERLAY_SANDBAG_WALL": 0,
    "OverlayType_OVERLAY_WOOD_WALL": 4,
    "OverlayType_OVERLAY_FENCE": 23,
}

MEMBERS = (
    "fn Init(",
    "fn Mark(",
    "fn Disown(",
    "fn Read_INI(",
    "fn Write_INI(",
    "fn operator_new_1(",
    "fn operator_delete(",
    "fn construct_2(",
)

BASE_FIELDS = """\
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub IsSentient: bool,
    pub IsFootprint: bool,
"""

CTOR_HEAD = """\
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut house: HousesType,
    ) {
"""

BASE_CTOR = """\
        (unsafe {
            ObjectClass::construct_2(
                &mut *(this as *mut ObjectClass),
                RTTIType_RTTI_SMUDGE,
                SmudgeHeapClass::ID(&*smudges_mut(), (this as *const c_void)),
            )
        });
"""

NOINIT_CTOR = """\
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null());
"""

NOINIT_BASE = """\
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (unsafe { ObjectClass::construct_1(&mut *(this as *mut ObjectClass), x) });
        (&raw mut (*this).Class).write(std::ptr::null());
"""

NEW_LOWERING = """\
                            {
                                let __p: *mut SmudgeClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                SmudgeClass::construct_3(
                                    __p,
                                    smudge,
                                    (unsafe { Cell_Coord_16(cell) }),
                                    HousesType_HOUSE_NONE,
                                );
                                __p
                            };
"""

NEW_POOL = """\
                            {
                                let __p: *mut SmudgeClass = SmudgeClass::operator_new_1(
                                    ::std::mem::size_of::<SmudgeClass>(),
                                ) as *mut SmudgeClass;
                                if !__p.is_null() {
                                    SmudgeClass::construct_2(
                                        __p,
                                        smudge,
                                        (unsafe { Cell_Coord_16(cell) }),
                                        HousesType_HOUSE_NONE,
                                    );
                                }
                                __p
                            };
"""

GLOBALS = """\
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `SMUDGE.CPP` names `Map`, `Smudges`, `SmudgeTypes`, `OverlayTypeRef`,
// `GameActive` and the strtok cursor; `GLOBALS.CPP` / `EXTERNS.H` supply them
// in the shipped tree. They are defined here so the shipped bodies keep their
// spelling; `lib.rs` drives them through the accessors below, and the C++ half
// of the harness defines its own in `cpp/extracted/smudge/smudgestub.cpp`.
// ---------------------------------------------------------------------------

/// One cell in the shipped defaults: `Smudge`/`Overlay` at their -1 sentinels,
/// `Owner` `HOUSE_NONE`, and `CellIndex` its own position -- the shipped
/// `MapClass` constructor's reachable state.
pub fn smudge_default_cell(index: i32) -> CellClass {
    CellClass {
        Smudge: SmudgeType_SMUDGE_NONE,
        SmudgeData: 0,
        Owner: HousesType_HOUSE_NONE,
        Overlay: OverlayType_OVERLAY_NONE,
        IsFlagged: false,
        CellIndex: index,
        RedrawCount: 0,
    }
}

/// The shipped 128 by 128 map, every cell at its default.
pub fn smudge_default_map() -> MapClass {
    let mut cells: [CellClass; 16384] = [smudge_default_cell(0); 16384];
    for index in 0..16384 {
        cells[index] = smudge_default_cell(index as i32);
    }
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        FlagToRedraw: 0,
        SubmitCount: 0,
        RemoveCount: 0,
        Array: cells,
        Flagged: [false; 16384],
    }
}

static mut SMUDGE_MAP: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(smudge_default_map);
static mut SMUDGE_OBJECTS: std::cell::LazyCell<SmudgeHeapClass> =
    std::cell::LazyCell::new(|| SmudgeHeapClass::default());
static mut SMUDGE_TYPES: std::cell::LazyCell<SmudgeTypeHeapClass> =
    std::cell::LazyCell::new(|| SmudgeTypeHeapClass::default());
static mut SMUDGE_OVERLAY: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| OverlayTypeClass::default());
static mut SMUDGE_GAME_ACTIVE: bool = false;
static mut SMUDGE_STRTOK_STATE: *mut c_char = std::ptr::null_mut();

/// `EXTERNS.H`'s map.
pub unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_MAP)
}

/// `GLOBALS.CPP:91`'s smudge object pool.
pub unsafe fn smudges_mut() -> &'static mut SmudgeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_OBJECTS)
}

/// `GLOBALS.CPP:91`'s smudge-type heap.
pub unsafe fn smudge_types_mut() -> &'static mut SmudgeTypeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_TYPES)
}

/// The flattened overlay heap's one singleton.
pub unsafe fn overlay_type_mut() -> &'static mut OverlayTypeClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_OVERLAY)
}

/// `EXTERNS.H`'s `GameActive`.
pub unsafe fn game_active_mut() -> &'static mut bool {
    &mut *&raw mut SMUDGE_GAME_ACTIVE
}

/// The stub `strtok`'s cursor.
pub unsafe fn smudge_strtok_state_mut() -> &'static mut *mut c_char {
    &mut *&raw mut SMUDGE_STRTOK_STATE
}

/// The base accessor's default object, the declared reduction for the pure
/// base `ObjectClass::Class_Of`.
static mut SMUDGE_OBJECT_TYPE: ObjectTypeClass = ObjectTypeClass {
    RTTI: RTTIType_RTTI_NONE,
    ID: 0,
    IniName: [0; 24],
    FullName: 0,
    IsSentient: false,
    IsFootprint: false,
};

pub unsafe fn object_type_mut() -> &'static mut ObjectTypeClass {
    &mut *&raw mut SMUDGE_OBJECT_TYPE
}

// ---------------------------------------------------------------------------
// The de-virtualised hooks.
// ---------------------------------------------------------------------------

/// The shipped `delete this` of `SmudgeClass::Mark`: the destructor's reached
/// body (`if (GameActive) Limbo(); Class = 0;`) followed by the pool operator
/// delete. The pool's memory is static, so the object never reaches the Rust
/// allocator.
pub unsafe fn CNC_Smudge_Delete_This_26(object: *mut SmudgeClass) {
    if !object.is_null() {
        if *game_active_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        (*object).Class = std::ptr::null();
        SmudgeClass::operator_delete((object as *mut c_void));
    }
}

/// The base `Class_Of` the derived override replaced in Rust: the closure has
/// exactly one concrete object, so the base accessor reads that object's
/// `Class` pointer. `SmudgeTypeClass` carries the `ObjectTypeClass` prefix, so
/// the cast is the shipped upcast.
impl ObjectClass {
    #[allow(dead_code)]
    pub unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (((*((self as *const ObjectClass) as *const SmudgeClass)).Class)
            as *const ObjectTypeClass);
    }
}
"""


def expect(haystack, needle, label):
    if needle not in haystack:
        raise SystemExit("patch_smudge_output: missing %s (%s)" % (label, needle))


def replace_once(text, needle, replacement, label):
    count = text.count(needle)
    if count != 1:
        raise SystemExit(
            "patch_smudge_output: %s expected exactly one site, found %d"
            % (label, count)
        )
    return text.replace(needle, replacement)


def hoist_type_base(text):
    """Copy `ObjectTypeClass`'s fields into `SmudgeTypeClass`."""
    if "pub IniName: [c_char; 24]," in text.split("pub struct SmudgeTypeClass", 1)[-1].split("impl", 1)[0]:
        return text          # already hoisted: idempotent for a re-run
    anchor = "pub struct SmudgeTypeClass {\n"
    expect(text, anchor, "the SmudgeTypeClass struct")
    return text.replace(anchor, anchor + BASE_FIELDS, 1)


def main():
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. The shipped constants, before any rewrite.
    for name, value in SHIPPED.items():
        pattern = r"pub const %s: \w+ = (-?\d+);" % re.escape(name)
        match = re.search(pattern, text)
        if not match:
            raise SystemExit("patch_smudge_output: missing constant %s" % name)
        if int(match.group(1)) != value:
            raise SystemExit(
                "patch_smudge_output: %s is %s, the shipped value is %d"
                % (name, match.group(1), value))

    # 2. The shipped geometry and the unit's own members.
    expect(text, "((128) * (128))", "MAP_CELL_TOTAL")
    expect(text, "((h) * (128))", "the Mark loop's MAP_CELL_W")
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")
    expect(text, "[bool; 256]", "the pool's flag array")
    for member in MEMBERS:
        expect(text, member, "a SmudgeClass member")

    # 3. The base fields cpp2rust dropped from the derived type.
    text = hoist_type_base(text)

    # 4. The shipped `ObjectClass` constructor does not touch `IsActive`: the
    #    pool operator new set it before construction. cpp2rust zeroes the two
    #    flags it does not see initialised, so those writes are removed.
    text = replace_once(
        text,
        "(&raw mut (*this).IsActive).write(0_u32);\n"
        "        (&raw mut (*this).IsRecentlyCreated).write(0_u32);\n"
        "        (&raw mut (*this).IsDown).write((false as u32));",
        "(&raw mut (*this).IsDown).write((false as u32));",
        "the ObjectClass constructor's IsActive preservation")

    # 5. The derived constructors' chained base calls.
    text = replace_once(text, CTOR_HEAD, CTOR_HEAD + BASE_CTOR,
                        "the SmudgeClass constructor")
    text = replace_once(text, NOINIT_CTOR, NOINIT_BASE,
                        "the SmudgeClass NoInit constructor")

    # 6. `Smudges.ID(this)` must name a real slot: the pool operator new, then
    #    the constructor -- the shipped order.
    text = replace_once(text, NEW_LOWERING, NEW_POOL,
                        "Read_INI's `new SmudgeClass`")

    # 7. The de-virtualised dispatch sites.
    text = replace_once(
        text,
        "if !(unsafe { (*this).Unlimbo(pos) }) {",
        "if !(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), pos) }) {",
        "the constructor's Unlimbo")
    text = replace_once(
        text,
        "if (unsafe { self.Mark(mark) }) {",
        "if (unsafe { ObjectClass::Mark(&mut *((self as *mut SmudgeClass)"
        " as *mut ObjectClass), mark) }) {",
        "Mark's ObjectClass::Mark call")
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass"
        " as *mut SmudgeClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)")
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass"
        " as *mut SmudgeClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)")
    text = replace_once(
        text,
        "let _arg1: *const ObjectClass = (self as *mut SmudgeClass);",
        "let _arg1: *const ObjectClass = (self as *mut SmudgeClass)"
        " as *const ObjectClass;",
        "Mark's Overlap_Up argument")

    # 8. The derived accessors and the base type's own name setter.
    text = replace_once(
        text,
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n"
        "        return &(*self.Class);\n    }",
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n"
        "        return (self.Class as *const ObjectTypeClass);\n    }",
        "SmudgeClass::Class_Of")
    text = replace_once(
        text,
        "(unsafe { ObjectTypeClass::Set_Name(&raw mut (*t), names[(i) as usize]) });",
        "(unsafe { ObjectTypeClass::Set_Name("
        "&raw mut (*t) as *mut ObjectTypeClass, names[(i) as usize]) });",
        "the pool init's Set_Name")

    # 8c. The two lowering shapes cpp2rust emits wrong for this closure: the
    #     derived object handed to the base's `Set_Active`, and the `%s`
    #     sprintf argument, which is a `CrtArg::Str` rather than `.into()`.
    text = replace_once(
        text,
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass)))",
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass))"
        " as *mut ObjectClass)",
        "operator new's Set_Active")
    text = replace_once(
        text,
        "((*stype).IniName.as_ptr()).into(),",
        "CrtArg::Str((*stype).IniName.as_ptr()),",
        "Write_INI's %s argument")

    # 9. The wrapper's entry points must be reachable.
    text = text.replace(
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        1)

    # 10. Route every LazyCell global read at its named accessor.
    accessors = (
        ("GameActive_0", "game_active_mut"),
        ("SmudgeTypes_20", "smudge_types_mut"),
        ("OverlayTypeRef_22", "overlay_type_mut"),
        ("Map_23", "map_mut"),
        ("Smudges_24", "smudges_mut"),
        ("SmudgeStrtokState_2", "smudge_strtok_state_mut"),
    )
    for raw_name, accessor in accessors:
        pattern = re.compile(
            r"std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)"
            % re.escape(raw_name))
        text, count = pattern.subn("%s()" % accessor, text)
        if count == 0:
            raise SystemExit(
                "patch_smudge_output: no global read for %s" % raw_name)

    # 11. Publish the globals and the de-virtualised hook.
    if "The object-model globals the translation reaches" in text:
        raise SystemExit("patch_smudge_output: globals are already published")
    text = text.rstrip() + "\n\n" + GLOBALS + "\n"

    # 12. No libc route remains and the braces balance.
    if "libc::" in text:
        raise SystemExit("patch_smudge_output: a libc route remains")
    if "object_type_mut" not in text:
        raise SystemExit("patch_smudge_output: the base type accessor is missing")
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_smudge_output: braces are unbalanced")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
