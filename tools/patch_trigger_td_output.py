#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``TriggerClass`` needs.

``TIBERIANDAWN/TRIGGER.CPP`` is the TD trigger unit: the constructor and
destructor, ``Init``, the three ``Spring`` overloads, ``Remove``, the INI
readers/writers, the name tables, ``As_Target``, the pool operators and
``Do_All_To_Hunt``. It includes the whole object model through ``function.h``;
the live bodies reach only the house/team/object/map surface flattened in
``cpp/extracted/trigger_td/triggerstub.h``.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: ``EVENT_NONE`` -1, ``EVENT_COUNT`` 16,
   ``ACTION_NONE`` -1, ``ACTION_COUNT`` 17, ``ACTION_ALLOWWIN`` 16,
   ``VOLATILE``/``SEMIPERSISTANT``/``PERSISTANT`` 0..2, ``KIND_TRIGGER`` 10.
2. **The class layout**: the TD ``TriggerClass`` fields at the shipped widths
   (``TARGET`` is the 16-bit unsigned short, ``Data`` the shipped four-byte
   long widened by the Linux host).
3. **The shipped body markers**: the three ``Spring`` overloads, ``Remove``'s
   four object sweeps and house loop, ``Read_INI``'s ``new TriggerClass``,
   ``As_Target``'s ``Build_Target(KIND_TRIGGER, ID)`` and ``Do_All_To_Hunt``.

Then it:

  * restores the constructor and destructor the normaliser dropped (the raw
    ``DefaultConstructibleUnsafe``/``DestructibleUnsafe`` impls), keeping the
    pool's ``IsActive`` hand-off;
  * lowers ``new TriggerClass`` and every ``delete`` back onto the pool's
    ``operator new``/``operator delete`` instead of a ``Box``;
  * defines the frame clock, the scenario-init guard, the play-as house, the
    game-active flag, the trigger pool, the per-house trigger lists, the cell
    triggers, the map, the waypoint table, the four object collections and the
    ``AnimClass`` counter;
  * leaves no ``libc``/``libcc2rs`` route and asserts the braces balance.

Usage: patch_trigger_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONSTRUCT_BODY = """\
impl TriggerClass {
    /// `TRIGGER.CPP:280-291`: the shipped constructor. The translator's
    /// normaliser dropped the `DefaultConstructibleUnsafe` impl; the body is
    /// restored here. `IsActive` is left to the pool's `operator new`.
    pub unsafe fn construct(this: *mut Self) {
        (*this).Team = std::ptr::null_mut();
        (*this).IsPersistant = TriggerClass_PersistantType_VOLATILE;
        (*this).AttachCount = 0;
        (*this).Event = EventType_EVENT_NONE;
        (*this).Action = TriggerClass_ActionType_ACTION_NONE;
        (*this).House = HousesType_HOUSE_NONE;
        (*this).DataCopy = {
            (*this).Data = 0_i32;  // cnc_long pin: long -> i32
            (*this).Data
        };
        (*this).Name[0] = ('\\0' as c_char);
        (*this).Team = std::ptr::null_mut();
    }
}
"""

DESTROY_BODY = """\
impl TriggerClass {
    /// `TRIGGER.CPP:308-321`: the shipped destructor. The translator's
    /// normaliser dropped the `DestructibleUnsafe` impl; the body is restored
    /// here verbatim.
    pub unsafe fn destroy(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7))
            && (((*this).House as i32) != (HousesType_HOUSE_NONE as i32)))
            && (((*this).Action as i32) == (TriggerClass_ActionType_ACTION_ALLOWWIN as i32))
        {
            if ((*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                    ((*this).House as i32),
                )
            }))
            .Blockage
                != 0)
            {
                (*(unsafe {
                    HouseHeap::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                        ((*this).House as i32),
                    )
                }))
                .Blockage
                .postfix_dec();
            }
            (*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                    ((*this).House as i32),
                )
            }))
            .BorrowedTime = (((15) * (4)) as u32);
        }
    }
}
"""

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TRIGGER.CPP` names the clock, the scenario-init guard, the play-as house,
// the game-active flag, the trigger pool, the per-house trigger lists, the
// cell triggers, the map, the waypoint table, the four object collections and
// the animation counter; `function.h`/`EXTERNS.H` supply them in the shipped
// tree. They are defined here so the shipped bodies keep their spelling;
// `lib.rs` drives them through the accessors below, and the C++ harness drives
// its own definitions from `cpp/extracted/trigger_td/triggerstub.cpp`.
// ---------------------------------------------------------------------------

/// `JSHELL.H`'s frame clock.
pub static mut Frame_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s scenario-init guard.
pub static mut ScenarioInit_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s play-as house.
pub static mut PlayerPtr_6: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());

/// `FUNCTION.H`'s game-active flag.
pub static mut GameActive_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

/// `EXTERNS.H`'s waypoint table.
pub static mut Waypoint_9: std::cell::LazyCell<[i16; 26]> =
    std::cell::LazyCell::new(|| [0_i16; 26]);

/// `ANIM.H`'s live-animation counter.
pub static mut Created_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s INI shape buffer size.
pub static mut ShapeBufferSize_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s trigger pool.
pub static mut Triggers_12: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());

/// `EXTERNS.H`'s per-cell trigger pointers.
pub static mut CellTriggers_13: std::cell::LazyCell<[*mut TriggerClass; 4096]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 4096]);

/// `EXTERNS.H`'s per-house trigger lists.
pub static mut HouseTriggers_15: std::cell::LazyCell<[TriggerList; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| TriggerList::default()));

/// `EXTERNS.H`'s house heap.
pub static mut Houses_16: std::cell::LazyCell<HouseHeap> =
    std::cell::LazyCell::new(|| HouseHeap::default());

/// `EXTERNS.H`'s map.
pub static mut Map_17: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `EXTERNS.H`'s four object collections.
pub static mut Units_18: std::cell::LazyCell<ObjectCollection_UnitClass__64_> =
    std::cell::LazyCell::new(|| ObjectCollection_UnitClass__64_::default());
pub static mut Infantry_19: std::cell::LazyCell<ObjectCollection_InfantryClass__64_> =
    std::cell::LazyCell::new(|| ObjectCollection_InfantryClass__64_::default());
pub static mut Buildings_20: std::cell::LazyCell<ObjectCollection_BuildingClass__64_> =
    std::cell::LazyCell::new(|| ObjectCollection_BuildingClass__64_::default());
pub static mut Terrains_21: std::cell::LazyCell<ObjectCollection_TerrainClass__64_> =
    std::cell::LazyCell::new(|| ObjectCollection_TerrainClass__64_::default());
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_trigger_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_shape(text: str) -> None:
    for name, value in (
            ("EventType_EVENT_NONE", -1),
            ("EventType_EVENT_COUNT", 16),
            ("EventType_EVENT_TIME", 10),
            ("EventType_EVENT_BUILD", 15)):
        pattern = r"pub const %s: EventType = %d;" % (re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_td_output: %s is not the shipped %d"
                % (name, value))
    for name, value in (
            ("TriggerClass_ActionType_ACTION_NONE", -1),
            ("TriggerClass_ActionType_ACTION_ALLOWWIN", 16),
            ("TriggerClass_ActionType_ACTION_COUNT", 17)):
        pattern = (r"pub const %s: TriggerClass_ActionType = %d;"
                   % (re.escape(name), value))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_td_output: %s is not the shipped %d"
                % (name, value))
    for name, value in (("VOLATILE", 0), ("SEMIPERSISTANT", 1),
                        ("PERSISTANT", 2)):
        pattern = (r"pub const TriggerClass_PersistantType_%s: "
                   r"TriggerClass_PersistantType = %d;"
                   % (re.escape(name), value))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_td_output: PersistantType::%s is not %d"
                % (name, value))
    if "pub const KindType_KIND_TRIGGER: KindType = 10;" not in text:
        raise SystemExit(
            "patch_trigger_td_output: KIND_TRIGGER is not the shipped 10")

    trigger = struct_body(text, "TriggerClass")
    for field, ty in (("Team", r"\*mut TeamTypeClass"),
                      ("IsActive", "u32"),
                      ("IsPersistant", "TriggerClass_PersistantType"),
                      ("AttachCount", "i32"),
                      ("Event", "EventType"),
                      ("Action", "TriggerClass_ActionType"),
                      ("House", "HousesType"),
                      ("Data", "i32"),
                      ("DataCopy", "i32"),
                      ("SaveLoadPadding", r"\[u8; 32\]")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), trigger):
            raise SystemExit(
                "patch_trigger_td_output: TriggerClass::%s is not %s"
                % (field, ty))

    for needle, why in (
            ("pub unsafe fn Spring_4(", "the object Spring is missing"),
            ("pub unsafe fn Spring_5(", "the cell Spring is missing"),
            ("pub unsafe fn Spring_6(", "the house Spring is missing"),
            ("pub unsafe fn Remove(", "Remove is missing"),
            ("ObjectCollection_InfantryClass__64_::Count(", "the infantry sweep is missing"),
            ("ObjectCollection_BuildingClass__64_::Count(", "the building sweep is missing"),
            ("ObjectCollection_UnitClass__64_::Count(", "the unit sweep is missing"),
            ("ObjectCollection_TerrainClass__64_::Count(", "the terrain sweep is missing"),
            ("TriggerList::Delete(", "the house list delete is missing"),
            ("pub unsafe fn Read_INI(", "Read_INI is missing"),
            ("pub unsafe fn Write_INI(", "Write_INI is missing"),
            ("pub unsafe fn Fill_In(", "Fill_In is missing"),
            ("pub unsafe fn As_Pointer(", "As_Pointer is missing"),
            ("pub unsafe fn As_Target(", "As_Target is missing"),
            ("Build_Target_2(", "Build_Target is missing"),
            ("KindType_KIND_TRIGGER", "the target kind is missing"),
            ("pub unsafe fn Do_All_To_Hunt_28(", "Do_All_To_Hunt is missing"),
            ("TriggerHeap::Allocate(", "the pool allocate is missing"),
            ("TriggerHeap::Free(", "the pool free is missing"),
            ("TriggerHeap::ID(", "the pool ID is missing"),
            ("(*this).AttachCount.postfix_dec();",
             "the attach-count decrement is missing")):
        if needle not in text:
            raise SystemExit("patch_trigger_td_output: " + why)



def fix_constructor(text: str) -> str:
    # Drop the normaliser-dropped constructor impl; the appendix re-emits it.
    pattern = re.compile(
        r"impl DefaultConstructibleUnsafe for TriggerClass \{\n"
        r"    unsafe fn default_constructor\(this: \*mut Self\) \{.*?\n    \}\n\}\n",
        re.S)
    if not pattern.search(text):
        raise SystemExit(
            "patch_trigger_td_output: the constructor impl moved")
    return pattern.sub("", text, count=1)


def fix_destructor(text: str) -> str:
    pattern = re.compile(
        r"impl DestructibleUnsafe for TriggerClass \{\n"
        r"    unsafe fn destroy\(this: \*mut Self\) \{.*?\n    \}\n\}\n",
        re.S)
    if not pattern.search(text):
        raise SystemExit(
            "patch_trigger_td_output: the destructor impl moved")
    return pattern.sub("", text, count=1)


def fix_new_and_delete(text: str) -> str:
    # `new TriggerClass()` must go through the pool's `operator new`.
    pattern = re.compile(
        r"(\w+) = \{\n"
        r"                let mut __p: \*mut TriggerClass = "
        r"Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\n"
        r"\n"
        r"                __p\n"
        r"            \};")
    text, count = pattern.subn(
        lambda m: (
            "%s = {\n"
            "                let mut __p: *mut TriggerClass = "
            "TriggerClass::operator_new(std::mem::size_of::<TriggerClass>()) "
            "as *mut TriggerClass;\n"
            "                if !__p.is_null() { TriggerClass::construct(__p); }\n"
            "                __p\n"
            "            };" % m.group(1)),
        text)
    if count != 1:
        raise SystemExit(
            "patch_trigger_td_output: the new-TriggerClass lowering moved (%d)"
            % count)

    # The INI writer passes four string pointers to `sprintf`; `CrtArg` has a
    # `Str` variant, so name them explicitly.
    for old, new in (
            ("(unsafe { TriggerClass::Name_From_Event((*trigger).Event) }).into(),",
             "CrtArg::Str(unsafe { TriggerClass::Name_From_Event((*trigger).Event) }),"),
            ("(unsafe { TriggerClass::Name_From_Action((*trigger).Action) }).into(),",
             "CrtArg::Str(unsafe { TriggerClass::Name_From_Action((*trigger).Action) }),"),
            ("(hname).into(),", "CrtArg::Str(hname),"),
            ("(tname).into(),", "CrtArg::Str(tname),")):
        if old not in text:
            raise SystemExit(
                "patch_trigger_td_output: the sprintf argument moved: " + old)
        text = text.replace(old, new, 1)

    # The support `cnc_sprintf` has no `%ld` conversion (it renders the
    # literal); the shipped `long` is the 32-bit Win32 long, pinned to i32
    # (cnc_long), so `%d` over the same Signed argument is the value.
    if text.count('c"%s,%s,%ld,%s,%s,%d"') != 1:
        raise SystemExit("patch_trigger_td_output: the Write_INI format moved")
    text = text.replace('c"%s,%s,%ld,%s,%s,%d"', 'c"%s,%s,%d,%s,%s,%d"', 1)

    # `delete trig` must run the destructor then the pool's `operator delete`.
    pattern = re.compile(
        r"\n(\s*)\{\n\s*let mut __p = trig;\n\s*if !__p\.is_null\(\) \{\n"
        r"\s*\n\s*::std::mem::drop\(Box::from_raw\(__p\)\)\n\s*\}\n\s*\};")
    text, count = pattern.subn(
        lambda m: (
            "\n%sif !trig.is_null() {\n"
            "%s    TriggerClass::destroy(trig);\n"
            "%s    TriggerClass::operator_delete(trig as *mut c_void);\n"
            "%s}" % (m.group(1), m.group(1), m.group(1), m.group(1))),
        text)
    if count != 9:
        raise SystemExit(
            "patch_trigger_td_output: the delete-trig lowering moved (%d)" % count)

    # `delete this` in Remove.
    pattern = re.compile(
        r"\n(\s*)\{\n\s*let mut __p = this;\n\s*if !__p\.is_null\(\) \{\n"
        r"\s*\n\s*::std::mem::drop\(Box::from_raw\(__p\)\)\n\s*\}\n\s*\};")
    text, count = pattern.subn(
        lambda m: (
            "\n%sTriggerClass::destroy(this);\n"
            "%sTriggerClass::operator_delete(this as *mut c_void);"
            % (m.group(1), m.group(1))),
        text)
    if count != 1:
        raise SystemExit(
            "patch_trigger_td_output: the delete-this lowering moved (%d)" % count)
    return text


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit("patch_trigger_td_output: the raft block is present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_trigger_td_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + CONSTRUCT_BODY + "\n" + DESTROY_BODY + "\n" + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_trigger_td_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::|DestructibleUnsafe::", text):
        raise SystemExit(
            "patch_trigger_td_output: a dropped runtime trait is still called")
    if "Box::from_raw(__p)" in text:
        raise SystemExit(
            "patch_trigger_td_output: a delete lowering survived")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_trigger_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_trigger_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_trigger_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_shape(text)
    text = fix_new_and_delete(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_trigger_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
