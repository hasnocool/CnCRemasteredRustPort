#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `TemplateClass` translation
needs.

`REDALERT/TEMPLATE.CPP` is five out-of-line members -- `Init`, `Mark`, the two
pool operators and the constructor -- over the shipped template pool heap. The
unit includes the whole object model through `function.h`; measured, its live
lines reach `Templates`, `TemplateTypes`, `TemplateTypeClass`, `ObjectClass`,
`CellClass`, `Map`, `Get_Icon_Set_Map`, the coordinate helpers and the two game
globals. `templatestub.h` supplies exactly those, with the foreign bases
flattened to the reached members, so this pass asserts the shipped shape
**before** it rewrites anything:

1. **The shipped numbering.** `RTTI_TEMPLATE` is 22 (`DEFINES.H:444`),
   `TEMPLATE_CLEAR1` is 0 and `TEMPLATE_NONE` is 65535 (`DEFINES.H:1741,2151`),
   `MARK_UP` is 0 and `MARK_DOWN` is 1 (`DEFINES.H:3000-3007`), and
   `LAYER_GROUND` is 1 (`DEFINES.H:1317-1326`).
2. **The shipped geometry.** `MAP_CELL_W`/`MAP_CELL_H` are 128
   (`DEFINES.H:514-516`); the Mark loop advances `y*MAP_CELL_W + x`, and a
   `CELL` is the shipped signed 16-bit value.
3. **The shipped pool behaviour.** The five `TemplateClass` members are present;
   the heap allocates the first false flag, zeroes the slot, sets `IsActive`
   true; `operator delete` clears `IsActive` and frees the slot.
4. **The shipped icon-map read.** `Class->ImageData` -> `Get_Icon_Set_Map`
   returns the icon set's first dword offset.

Then it de-virtualises the one base call the translator could not dispatch:
this closure has exactly one concrete object, `TemplateClass`, so the base
`Class_Of` routes at that class, the base `Mark`/`Unlimbo`/`Limbo` dispatch
sites route at `TemplateClass`, and the two `delete this` steps are spelled by
the `CNC_Template_Delete_This` hook (the pool memory is static; it must never
reach the Rust allocator).

Finally it publishes the six globals the translation reaches (`Map`,
`Templates`, `TemplateTypes`, `GameActive`, `ScenarioInit`, `LastTheater`) with
the shipped defaults, plus accessors so `rust/cnc_template/src/lib.rs` can drive
the same world the C++ harness drives.

Usage: patch_template_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped constants, read off `DEFINES.H`.
SHIPPED = {
    "RTTIType_RTTI_TEMPLATE": 22,
    "TemplateType_TEMPLATE_CLEAR1": 0,
    "TemplateType_TEMPLATE_NONE": 65535,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "LayerType_LAYER_GROUND": 1,
    "LandType_LAND_CLEAR": 0,
    "LandType_LAND_ROCK": 3,
    "LandType_LAND_WALL": 4,
    "LandType_LAND_ROUGH": 7,
    "OverlayType_OVERLAY_NONE": -1,
    "SmudgeType_SMUDGE_NONE": -1,
}

# The five members and the two pool operators, spelled as the translation must
# carry them.
MEMBERS = (
    "fn Init(",
    "fn Mark(",
    "fn operator_new_1(",
    "fn operator_delete(",
    "fn construct_2(",
)

HEAP_LINES = (
    "(*this).ActiveCount.postfix_inc();",
    "(*this).FreeFlag[(index) as usize] = true;",
    "(*this).ActiveCount.postfix_dec();",
    "(*this).FreeFlag[(index) as usize] = false;",
)

GLOBALS = """\
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `TEMPLATE.CPP` names `Templates`, `TemplateTypes`, `Map`, `GameActive`,
// `ScenarioInit` and `LastTheater`, and `GLOBALS.CPP` supplies them in the
// shipped tree. They are defined here so the five shipped bodies keep their
// spelling; `lib.rs` drives them through the accessors below, and the C++
// harness drives its own definitions from `cpp/extracted/template/templatestub.cpp`.
// ---------------------------------------------------------------------------

const TICK_POOL_CAP: usize = 256;

fn template_default_cell(index: i32) -> CellClass {
    CellClass {
        TType: TemplateType_TEMPLATE_NONE,
        TIcon: 0,
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Smudge: SmudgeType_SMUDGE_NONE,
        SmudgeData: 0,
        Land: LandType_LAND_CLEAR,
        CellIndex: index,
        RedrawCount: 0,
        RecalcCount: 0,
    }
}

fn template_default_map() -> MapClass {
    let mut cells: [CellClass; 16384] = [template_default_cell(0); 16384];
    for index in 0..16384 {
        cells[index] = template_default_cell(index as i32);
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

fn template_default_types() -> TemplateTypeHeapClass {
    let mut types: TemplateTypeHeapClass = unsafe { std::mem::zeroed() };
    types.Active = 0;
    for index in 0..TICK_POOL_CAP {
        let cell = &mut types.Cells[index];
        cell.IsSentient = false;
        cell.IsFootprint = false;
        cell.ImageData = std::ptr::null();
        cell.Type = TemplateType_TEMPLATE_CLEAR1;
        cell.Theater = 0;
        cell.Width = 0;
        cell.Height = 0;
    }
    types
}

static mut TEMPLATE_MAP: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(template_default_map);
static mut TEMPLATE_OBJECTS: std::cell::LazyCell<TemplateHeapClass> =
    std::cell::LazyCell::new(|| TemplateHeapClass::default());
static mut TEMPLATE_TYPES: std::cell::LazyCell<TemplateTypeHeapClass> =
    std::cell::LazyCell::new(template_default_types);
static mut TEMPLATE_GAME_ACTIVE: bool = false;
static mut TEMPLATE_SCENARIO_INIT: i32 = 0;
static mut TEMPLATE_LAST_THEATER: TheaterType = TheaterType_THEATER_TEMPERATE;

/// `EXTERNS.H`'s map, with every cell starting `TEMPLATE_NONE`.
pub unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_MAP)
}

/// `EXTERNS.H:...`'s template pool.
pub unsafe fn templates_mut() -> &'static mut TemplateHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_OBJECTS)
}

/// `EXTERNS.H:232`'s template-type heap.
pub unsafe fn template_types_mut() -> &'static mut TemplateTypeHeapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut TEMPLATE_TYPES)
}

/// `EXTERNS.H:313`'s `GameActive`.
pub unsafe fn game_active_mut() -> &'static mut bool {
    &mut *&raw mut TEMPLATE_GAME_ACTIVE
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub unsafe fn scenario_init_mut() -> &'static mut i32 {
    &mut *&raw mut TEMPLATE_SCENARIO_INIT
}

/// `GLOBALS.CPP`'s `LastTheater`.
pub unsafe fn last_theater_mut() -> &'static mut TheaterType {
    &mut *&raw mut TEMPLATE_LAST_THEATER
}
"""

# The de-virtualised hook and base accessor. `delete this` was lowered by the
# pre-pass to `CNC_Template_Delete_This`; the shipped delete-expression runs
# `~TemplateClass()` and then the pool operator delete, in that order.
HOOKS = """\
/// The shipped `delete this` of `TemplateClass::Mark`: the inline destructor
/// (`if (GameActive) Limbo(); Class = 0;`) followed by the pool operator
/// delete. The pool's memory is static, so the object is never freed with the
/// Rust allocator.
pub unsafe fn CNC_Template_Delete_This_14(object: *mut TemplateClass) {
    if !object.is_null() {
        if *game_active_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        (*object).Class = std::ptr::null_mut();
        TemplateClass::operator_delete((object as *mut c_void));
    }
}

/// `TYPE.H`'s two reached virtuals. cpp2rust drops a base method that the
/// derived class overrides; `TemplateTypeClass::Coord_Fixup` is the unit's
/// reached `Coord_Whole`, and the image pointer is the shipped member.
impl ObjectTypeClass {
    #[allow(dead_code)]
    pub unsafe fn Get_Image_Data(&self) -> *const c_void {
        return self.ImageData;
    }
    #[allow(dead_code)]
    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return coord;
    }
}

impl ObjectClass {
    /// `ABSTRACT.H:129`: the base default the shipped `Unlimbo` calls.
    #[allow(dead_code)]
    pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: c_char) -> MoveType {
        return MoveType_MOVE_OK;
    }

    /// The single-derivative de-virtualisation of `ObjectClass::Class_Of`: the
    /// closure has exactly one concrete object, `TemplateClass`, so the base
    /// accessor reads that object's `Class` pointer.
    #[allow(dead_code)]
    pub unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (((*((self as *const ObjectClass) as *const TemplateClass)).Class) as *const ObjectTypeClass);
    }
}

/// The derived accessor has the same single cast.
impl TemplateClass {
    pub unsafe fn Class_Of_public(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
}
"""

MARKER = "// The object-model globals the translation reaches but could not define."


def expect(haystack: str, needle: str, label: str) -> None:
    if needle not in haystack:
        raise SystemExit("patch_template_output: missing %s (%s)" % (label, needle))


def replace_once(text: str, needle: str, replacement: str, label: str) -> str:
    count = text.count(needle)
    if count != 1:
        raise SystemExit(
            "patch_template_output: %s expected exactly one site, found %d"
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
            raise SystemExit("patch_template_output: missing constant %s" % name)
        if int(match.group(1)) != value:
            raise SystemExit(
                "patch_template_output: %s is %s, the shipped value is %d"
                % (name, match.group(1), value)
            )

    # 2. The shipped map extent and the Mark loop's multiplier.
    expect(text, "((128) * (128))", "MAP_CELL_TOTAL")
    expect(text, "((y) * (128))", "the Mark loop's MAP_CELL_W")
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")

    # 3. The five members and the reached pool arithmetic.
    for member in MEMBERS:
        expect(text, member, "the TemplateClass member")
    for line in HEAP_LINES:
        expect(text, line, "the reached heap arithmetic")
    expect(text, "(*(ptr as *mut TemplateClass)).IsActive = (false as u32);", "operator delete's IsActive clear")
    expect(text, "(*(ptr as *mut TemplateClass)).IsActive = (true as u32);", "operator new's IsActive set")
    expect(text, "(*this).Size = size;", "the heap slot size")

    # 4. The icon set and the shipped template constants in the unit's own body.
    expect(text, "Get_Icon_Set_Map_6(iset)", "the icon-map read")
    expect(text, "TemplateType_TEMPLATE_CLEAR1", "the clear template")
    expect(text, "TemplateType_TEMPLATE_NONE", "the none template")

    # 4b. The shipped `ObjectClass` constructor does not touch `IsActive`; the
    #     pool `operator new` set it before construction. cpp2rust zeroes the
    #     two bitfields it does not see initialised, so remove those two writes
    #     to keep the shipped order (new -> constructor).
    text = replace_once(
        text,
        "(&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsRecentlyCreated).write(0_u32);\n        (&raw mut (*this).IsDown).write((false as u32));",
        "(&raw mut (*this).IsDown).write((false as u32));",
        "the ObjectClass constructor's IsActive preservation",
    )

    # 5. Restore the base constructors cpp2rust drops from a derived class.
    #    The shipped constructor chains `ObjectClass(RTTI_TEMPLATE,
    #    Templates.ID(this))`; the no-initialise constructor chains
    #    `ObjectClass(x)`. Both run before the derived members.
    base_ctor = (
        "(unsafe { ObjectClass::construct_2(&mut *(this as *mut ObjectClass), "
        "RTTIType_RTTI_TEMPLATE, TemplateHeapClass::ID(&*templates_mut(), "
        "(this as *const c_void))) });\n        "
    )
    text = replace_once(
        text,
        "(&raw mut (*this).Class).write(\n            (unsafe {\n                TemplateTypeHeapClass::Ptr(",
        base_ctor + "(&raw mut (*this).Class).write(\n            (unsafe {\n                TemplateTypeHeapClass::Ptr(",
        "the TemplateClass base constructor",
    )
    text = replace_once(
        text,
        "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {\n        (&raw mut (*this).Class).write(std::ptr::null_mut());",
        "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {\n        (unsafe { ObjectClass::construct_1(&mut *(this as *mut ObjectClass), x) });\n        (&raw mut (*this).Class).write(std::ptr::null_mut());",
        "the TemplateClass NoInit base constructor",
    )

    # 6. De-virtualise the base calls the translator cannot dispatch. Each site
    #    is present exactly once in this translation.
    text = replace_once(
        text,
        "(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_5(pos) }), (0 as c_char)) });",
        "(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_5(pos) }), (0 as c_char)) });",
        "the constructor's Unlimbo",
    )
    text = replace_once(
        text,
        "let iset: *const c_void = (unsafe { self.Get_Image_Data() });",
        "let iset: *const c_void = (unsafe { ObjectClass::Get_Image_Data(&*((self as *mut TemplateClass) as *mut ObjectClass)) });",
        "Mark's Get_Image_Data",
    )
    text = replace_once(
        text,
        "(unsafe { self.Mark(mark) })",
        "(unsafe { ObjectClass::Mark(&mut *((self as *mut TemplateClass) as *mut ObjectClass), mark) })",
        "Mark's ObjectClass::Mark call",
    )
    text = replace_once(
        text,
        "self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });",
        "self.Coord = (unsafe { Coord_Whole_0(coord) });",
        "Unlimbo's Coord_Fixup",
    )
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)",
    )
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)",
    )

    # 7. Replace the lowered LazyCell global reads with named accessors.
    for raw, accessor in (
        ("Map_10", "map_mut"),
        ("Templates_11", "templates_mut"),
        ("TemplateTypes_12", "template_types_mut"),
        ("GameActive_7", "game_active_mut"),
        ("ScenarioInit_8", "scenario_init_mut"),
        ("LastTheater_9", "last_theater_mut"),
    ):
        pattern = re.compile(
            r"std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)" % raw
        )
        text, count = pattern.subn("%s()" % accessor, text)
        if count == 0:
            raise SystemExit(
                "patch_template_output: no global read for %s" % raw
            )

    # The derived Class_Of returns the concrete type's pointer, cast to the
    # base's pointer type (the structs share the shipped prefix layout).
    text = replace_once(
        text,
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*self.Class);\n    }",
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return (self.Class as *const ObjectTypeClass);\n    }",
        "TemplateClass::Class_Of",
    )

    # Make the derived Mark callable from the wrapper's ABI.
    text = text.replace(
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {\n        assert!(",
        1,
    )

    # 8. Publish the globals and the de-virtualised hook.
    if MARKER in text:
        raise SystemExit("patch_template_output: globals are already published")
    text = text.rstrip() + "\n\n" + GLOBALS + "\n" + HOOKS

    # 9. No libc route remains and the braces balance.
    if "libc::" in text:
        raise SystemExit("patch_template_output: a libc route remains")
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_template_output: braces are unbalanced")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
