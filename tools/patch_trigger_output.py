#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `TriggerClass` needs.

`REDALERT/TRIGGER.CPP` is `TriggerClass`: the constructor and destructor,
`Init`, `Spring`, the pool `new`/`delete`, `As_Target`, `Find_Or_Make` and
`Detach`. It includes the whole object model through `function.h`; measured,
the live lines reach only `TriggerTypeClass`'s fields and `Attaches_To`,
`ObjectClass::Trigger`, the event/action recorders, the three trigger pools,
the house heap, the map, the two trigger-ID counters and
`Detach_This_From_All`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `RTTI_TRIGGER` 26, `RTTI_TRIGGERTYPE` 27,
   `TEVENT_ANY` 8, `TACTION_ALLOWWIN` 15, `ATTACH_GENERAL` 0x10,
   `ATTACH_MAP` 0x04, the four `MULTI_*` styles and the three
   `PersistantType` values.
2. **The class layouts**: the `TriggerClass` fields at the shipped widths,
   the trigger-type fields, and the pools' reached surfaces.
3. **`Spring`'s shipped order**: the first event, the forced-cell override,
   the `EventControl` switch, the semi-persistant detach, the
   `EventControl`/`ActionControl` action dispatch, the `!IsActive` early
   answer, the volatile/semi-persistant delete, and the reset pair.
4. **`As_Target` is `Build_Target(RTTI_TRIGGER, ID)`**, and `Detach`'s body is
   the target-kind test.

Then it:

  * restores the `IsActive` flag the constructor must leave alone (the pool's
    `operator new` sets it true before construction; the translator zeroed it);
  * restores the destructor the normaliser dropped (it arrived as a
    `DestructibleUnsafe` impl), with the two trigger-ID decrements and the
    house-blockage arm;
  * lowers `new TriggerClass(...)` and `delete this` back onto the pool's
    `operator new`/`operator delete` instead of a `Box`;
  * defines the frame clock, the two ID counters, the three pools, the house
    heap, the map, the game-active flag and the `Detach_This_From_All`
    recorder;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_trigger_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

RTTI_PINS = (("RTTI_TRIGGER", 26), ("RTTI_TRIGGERTYPE", 27))
MULTI_PINS = (("MULTI_ONLY", 0), ("MULTI_AND", 1), ("MULTI_OR", 2),
              ("MULTI_LINKED", 3))
PERSIST_PINS = (("VOLATILE", 0), ("SEMIPERSISTANT", 1), ("PERSISTANT", 2))

DESTROY_BODY = """\
impl TriggerClass {
    /// `TRIGGER.CPP:236-269`: the shipped destructor. The translator's
    /// normaliser dropped the `DestructibleUnsafe` impl; the body is restored
    /// here verbatim apart from the two empty member destructors.
    pub unsafe fn destroy(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Class) }))
            && ((((unsafe {
                TriggerTypeClass::Attaches_To(
                    &raw const (*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    })
                    .cast_const()),
                )
            }) as i32)
                & (AttachType_ATTACH_GENERAL as i32))
                != (0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7))
                >= (unsafe {
                    TriggerVector::ID(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut LogicTriggers_9,
                        )),
                        this,
                    )
                }))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)).postfix_dec();
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)) < (0))
                    && ((unsafe {
                        TriggerVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicTriggers_9,
                            )),
                        )
                    }) == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggerID_7)) = 0;
                }
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Class) }))
            && ((((unsafe {
                TriggerTypeClass::Attaches_To(
                    &raw const (*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    })
                    .cast_const()),
                )
            }) as i32)
                & (AttachType_ATTACH_MAP as i32))
                != (0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6))
                >= (unsafe {
                    TriggerVector::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_10)),
                        this,
                    )
                }))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)).postfix_dec();
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)) < (0))
                    && ((unsafe {
                        TriggerVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MapTriggers_10,
                            )),
                        )
                    }) == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggerID_6)) = 0;
                }
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_13))
            && (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .House as i32)
                != (HousesType_HOUSE_NONE as i32)))
            && (((*(unsafe { CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Action1
                .Action as i32)
                == (TActionType_TACTION_ALLOWWIN as i32))
        {
            if ((*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                    ((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .House as i32),
                )
            }))
            .Blockage
                != 0)
            {
                (*(unsafe {
                    HouseHeap::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                        ((*(unsafe {
                            CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .House as i32),
                    )
                }))
                .Blockage
                .postfix_dec();
            }
            (*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_11)),
                    ((*(unsafe {
                        CCPtr_TriggerTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .House as i32),
                )
            }))
            .BorrowedTime = (((15) * (4)) as u32);
        }
        (*this).ID = -1_i32;
    }
}
"""

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TRIGGER.CPP` names the frame clock, the two trigger-ID counters, the three
// trigger pools, the house heap, the map, the game-active flag and
// `Detach_This_From_All`; `function.h`/`EXTERNS.H` supply them in the shipped
// tree. They are defined here so the shipped bodies keep their spelling;
// `lib.rs` drives them through the accessors below, and the C++ harness drives
// its own definitions from `cpp/extracted/trigger/triggerstub.cpp`.
// ---------------------------------------------------------------------------

/// `JSHELL.H:342`'s frame clock, the shipped four-byte `long`.
pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H:155-156`.
pub static mut MapTriggerID_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LogicTriggerID_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H:219,251-252`.
pub static mut Triggers_8: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());
pub static mut LogicTriggers_9: std::cell::LazyCell<TriggerVector> =
    std::cell::LazyCell::new(|| TriggerVector::default());
pub static mut MapTriggers_10: std::cell::LazyCell<TriggerVector> =
    std::cell::LazyCell::new(|| TriggerVector::default());

/// `EXTERNS.H:211`.
pub static mut Houses_11: std::cell::LazyCell<HouseHeap> =
    std::cell::LazyCell::new(|| HouseHeap::default());

/// `EXTERNS.H:187-191`.
pub static mut Map_12: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `FUNCTION.H:275`.
pub static mut GameActive_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

/// `FUNCTION.H`'s detach helper, outside this unit's closure: the recorder
/// the differential compares. The C++ side is
/// `cpp/extracted/trigger/triggerstub.cpp`.
pub unsafe fn Detach_This_From_All_14(target: i32, all: bool) {
    crate::fx_detach(target, all)
}
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_trigger_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in RTTI_PINS:
        pattern = r"pub const RTTIType_%s: RTTIType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_output: %s is not the shipped %d" % (name, value))
    for name, value in MULTI_PINS:
        pattern = r"pub const MultiStyleType_%s: MultiStyleType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_output: %s is not the shipped %d" % (name, value))
    for name, value in PERSIST_PINS:
        pattern = (r"pub const TriggerTypeClass_PersistantType_%s: "
                   r"TriggerTypeClass_PersistantType = %d;" % (re.escape(name), value))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_output: PersistantType::%s is not %d" % (name, value))
    for name, value in (("AttachType_ATTACH_MAP", 4),
                        ("AttachType_ATTACH_GENERAL", 16),
                        ("TActionType_TACTION_ALLOWWIN", 15),
                        ("TEventType_TEVENT_ANY", 8)):
        pattern = r"pub const %s: [A-Za-z]+ = %d;" % (re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigger_output: %s is not the shipped %d" % (name, value))

    trigger = struct_body(text, "TriggerClass")
    for field, ty in (("RTTI", "RTTIType"), ("ID", "i32"),
                      ("Class", "CCPtr_TriggerTypeClass_"),
                      ("Event1", "TDEventClass"), ("Event2", "TDEventClass"),
                      ("IsActive", "u32"), ("AttachCount", "i32"),
                      ("Cell", "i16"), ("SaveLoadPadding", "[u8; 32]")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, re.escape(ty)),
                         trigger):
            raise SystemExit(
                "patch_trigger_output: TriggerClass::%s is not %s" % (field, ty))

    kind = struct_body(text, "TriggerTypeClass")
    for field, ty in (("IsPersistant", "TriggerTypeClass_PersistantType"),
                      ("House", "HousesType"), ("Event1", "TEventClass"),
                      ("Event2", "TEventClass"),
                      ("EventControl", "MultiStyleType"),
                      ("Action1", "TActionClass"), ("Action2", "TActionClass"),
                      ("ActionControl", "MultiStyleType"),
                      ("Attach", "AttachType")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, re.escape(ty)),
                         kind):
            raise SystemExit(
                "patch_trigger_output: TriggerTypeClass::%s is not %s"
                % (field, ty))

    # The pools' reached surfaces.
    for needle in ("pub unsafe fn Allocate(this: *mut Self) -> *mut c_void",
                   "pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32",
                   "pub unsafe fn Free_All(this: *mut Self) -> i32",
                   "pub unsafe fn ID(this: *const Self, mut pointer: *const TriggerClass) -> i32",
                   "pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass",
                   "pub unsafe fn Fixture_Set(this: *mut Self, mut index: i32, mut pointer: *mut TriggerClass)",
                   "pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass"):
        if needle not in text:
            raise SystemExit(
                "patch_trigger_output: the pool surface `%s` is missing" % needle)

    # `Spring`'s shipped order.
    for needle, why in (
            ("TEventClass::operator_call(", "the first event call is missing"),
            ("MultiStyleType_MULTI_ONLY", "the event-control switch is missing"),
            ("MultiStyleType_MULTI_AND", "the and-event arm is missing"),
            ("MultiStyleType_MULTI_LINKED", "the linked-event arm is missing"),
            ("TriggerTypeClass_PersistantType_SEMIPERSISTANT",
             "the semi-persistant branch is missing"),
            ("(*obj).Trigger = std::ptr::null_mut();",
             "the object detach is missing"),
            (".Trigger = std::ptr::null_mut();", "the cell detach is missing"),
            ("(*this).AttachCount.postfix_dec();",
             "the attach-count decrement is missing"),
            ("TActionClass::operator_call(", "the action call is missing"),
            ("TriggerTypeClass_PersistantType_VOLATILE",
             "the volatile branch is missing"),
            ("Detach_This_From_All_14(", "the detach-all call is missing"),
            ("TEventClass::Reset(", "the event reset is missing"),
            ("if !((*this).IsActive != 0)", "the active guard is missing")):
        if needle not in text:
            raise SystemExit("patch_trigger_output: " + why)

    # `As_Target` and `Detach`.
    if "Build_Target_3(RTTIType_RTTI_TRIGGER, (*this).ID)" not in text:
        raise SystemExit(
            "patch_trigger_output: As_Target is not Build_Target(RTTI_TRIGGER, ID)")
    if "Is_Target_TriggerType_5(target)" not in text:
        raise SystemExit(
            "patch_trigger_output: Detach lost the target-kind test")

    # The initialiser sets `IsActive`; the pool's `operator new` already did,
    # and the shipped constructor must not clobber it.
    if "(&raw mut (*this).IsActive).write(0_u32);" not in text:
        raise SystemExit(
            "patch_trigger_output: the constructor's IsActive write is absent")


def fix_active_flag(text: str) -> str:
    marker = ("CCPtr_TriggerTypeClass_::construct_2(&raw mut (*this).Class, "
              "trigtype);")
    if marker not in text:
        raise SystemExit(
            "patch_trigger_output: TriggerClass::construct_1 is missing")
    old = marker + "\n        \n        \n        (&raw mut (*this).IsActive).write(0_u32);"
    if old not in text:
        raise SystemExit(
            "patch_trigger_output: the constructor's IsActive write moved")
    return text.replace(
        old,
        marker + "\n        \n        \n        /* `IsActive` is set by the "
        "pool's `operator new` before construction. */",
        1)


def fix_new_and_delete(text: str) -> str:
    # `new TriggerClass(trigtype)` must go through the pool's `operator new`.
    old = """    let mut trig: *mut TriggerClass = {
        let mut __p: *mut TriggerClass = Box::leak(Box::new(std::mem::zeroed()));
        TriggerClass::construct_3(__p, trigtype);
        __p
    };"""
    new = """    let mut trig: *mut TriggerClass = {
        let mut __p: *mut TriggerClass = TriggerClass::operator_new_15(
            ::std::mem::size_of::<TriggerClass>(),
        ) as *mut TriggerClass;
        if !__p.is_null() {
            TriggerClass::construct_1(__p, trigtype);
        }
        __p
    };"""
    if old not in text:
        raise SystemExit(
            "patch_trigger_output: Find_Or_Make's new lowering moved")
    text = text.replace(old, new, 1)

    # `delete this` must run the destructor then the pool's `operator delete`.
    pattern = re.compile(
        r"\n\s*\{\s*\n\s*let mut __p = this;\s*\n\s*if !__p\.is_null\(\) \{\s*\n"
        r"\s*\n\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\n\s*\}\s*\n\s*\};")
    if not pattern.search(text):
        raise SystemExit(
            "patch_trigger_output: the delete-this lowering moved")
    return pattern.sub(
        "\n                    TriggerClass::destroy(this);\n"
        "                    TriggerClass::operator_delete(this as *mut c_void);",
        text, count=1)


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit("patch_trigger_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_trigger_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + DESTROY_BODY + "\n" + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_trigger_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::|DestructibleUnsafe::", text):
        raise SystemExit(
            "patch_trigger_output: a dropped runtime trait is still called")
    if "construct_3(__p, trigtype)" in text:
        raise SystemExit(
            "patch_trigger_output: the phantom constructor call survived")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_trigger_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_trigger_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_trigger_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = fix_active_flag(text)
    text = fix_new_and_delete(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_trigger_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
