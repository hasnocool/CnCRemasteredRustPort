#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``EventClass`` needs.

``TIBERIANDAWN/EVENT.CPP`` is the TD event unit: the ten constructors, the
``EventLength``/``EventNames`` tables and ``Execute``. It includes the whole
object model through ``function.h``/``ccdde.h``; the live bodies reach only
the house/object/map/theme/voice surface flattened in
``cpp/extracted/event_td/eventstub.h``.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: ``EMPTY`` 0 .. ``PROCESS_TIME`` 26,
   ``LAST_EVENT`` 27, ``KIND_TRIGGER`` is not used here but ``KIND_CELL``
   is 1, ``ANIM_BEACON`` 79, ``MISSION_GUARD_AREA`` 9, ``MISSION_ENTER``
   6, ``RADIO_HELLO`` 2, ``RADIO_OVER_OUT`` 3, ``THEME_NONE`` -1,
   ``SDLG_OPTIONS`` 1.
2. **The class layout**: ``EventClass`` carries ``Type``/``Frame``/``ID``/
   ``IsExecuted``/``MPlayerID`` and the ``Data`` union; ``SpecialClass``
   carries its thirty one-bit members.
3. **The shipped body markers**: the ten ``construct_N`` bodies, the
   ``EventLength``/``EventNames`` tables, ``Execute``, ``As_Techno``,
   ``Clicked_As_Target`` and the pool-free `new AnimClass`.

Then it:

  * packs ``SpecialClass`` back to the shipped one-word bitfield layout
    (the translator widens each bit to a ``u32``; the two reached bits are
    rewritten to mask tests on the single word);
  * restores the inline default constructor the normaliser dropped
    (``Type = EMPTY``) and repairs the switch-scoped `flip` buffer the
    TIMING case reuses;
  * defines the frame clock, the play-as house, the game-active flag, the
    special options, the pending dialog, the house heap, the animation
    recorders, the message list, the message colors, the map, the theme
    control, the DDE server, the game options, the multiplayer timing
    globals and the three target registries;
  * leaves no ``libc``/``libcc2rs`` route and asserts the braces balance.

Usage: patch_event_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

SPECIAL_CLASS = """\
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub Bits: u32,
}
"""

DEFAULT_CONSTRUCT = """\
impl EventClass {
    /// `EVENT.H`: the shipped inline default constructor, restored here
    /// (the normaliser dropped it). It sets only `Type = EMPTY`; the
    /// translator's zero-initialisation convention writes the other
    /// fields first, as in every other `construct_N` body.
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).Data).write(<anon_48>::default());
        (*this).Type = EventClass_EventType_EMPTY;
    }
}
"""

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `EVENT.CPP` names the frame clock, the play-as house, the game-active
// flag, the special options, the pending dialog, the house heap, the
// animation recorders, the message list, the message colors, the map, the
// theme control, the DDE server, the game options, the multiplayer timing
// globals and the three target registries; `function.h`/`EXTERNS.H` supply
// them in the shipped tree. They are defined here so the shipped bodies
// keep their spelling; `lib.rs` drives them through the accessors below,
// and the C++ harness drives its own definitions from
// `cpp/extracted/event_td/eventstub.cpp`.
// ---------------------------------------------------------------------------

/// `JSHELL.H`'s frame clock.
pub static mut Frame_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s play-as house.
pub static mut PlayerPtr_4: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());

/// `EXTERNS.H`'s game-active flag.
pub static mut GameActive_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

/// `SPECIAL.H`'s global special options.
pub static mut Special_6: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass::default());

/// `EXTERNS.H`'s pending dialog.
pub static mut SpecialDialog_7: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s house heap.
pub static mut Houses_16: std::cell::LazyCell<HouseHeap> =
    std::cell::LazyCell::new(|| HouseHeap::default());

/// `ANIM.H`'s animation recorders.
pub static mut Created_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastType_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastCoord_19: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastOwner_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastVisible_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastKillTime_22: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| 0);
pub static mut KillCalls_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `MSGLIST.H`'s message list.
pub static mut Messages_25: std::cell::LazyCell<MessageList> =
    std::cell::LazyCell::new(|| MessageList::default());

/// `EXTERNS.H`'s per-player message colors.
pub static mut MPlayerTColors_26: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);

/// `MAP.H`'s map.
pub static mut Map_27: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `THEME.H`'s theme control.
pub static mut Theme_28: std::cell::LazyCell<ThemeControl> =
    std::cell::LazyCell::new(|| ThemeControl::default());

/// `CCDDE.H`'s DDE server.
pub static mut DDEServer_29: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| DDEServerClass::default());

/// `SESSION.H`'s game options.
pub static mut Options_30: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| OptionsClass::default());

/// `EXTERNS.H`'s multiplayer timing globals.
pub static mut MPlayerMaxAhead_31: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut NewMaxAheadFrame1_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut NewMaxAheadFrame2_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut DesiredFrameRate_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCount_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerID_36: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut TheirProcessTime_37: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| [0; 5]);

/// The stub's target registries, keyed by the 12-bit target mantissa.
pub static mut CNC_Event_Technos_38: std::cell::LazyCell<[*mut TechnoClass; 64]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 64]);
pub static mut CNC_Event_Buildings_39: std::cell::LazyCell<[*mut BuildingClass; 64]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 64]);
pub static mut CNC_Event_Objects_40: std::cell::LazyCell<[*mut ObjectClass; 64]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 64]);
"""

MARKER = "// The object-model state the translation reaches but could not define."


def assert_shape(text: str) -> None:
    for name, value in (
            ("EventClass_EventType_EMPTY", 0),
            ("EventClass_EventType_ALLY", 1),
            ("EventClass_EventType_PROCESS_TIME", 26),
            ("EventClass_EventType_LAST_EVENT", 27),
            ("KindType_KIND_CELL", 1),
            ("MissionType_MISSION_ENTER", 6),
            ("MissionType_MISSION_GUARD_AREA", 9),
            ("RadioMessageType_RADIO_HELLO", 2),
            ("RadioMessageType_RADIO_OVER_OUT", 3),
            ("ThemeType_THEME_NONE", -1)):
        if not re.search(r"pub const %s: \w+ = %d;" % (re.escape(name), value), text):
            raise SystemExit(
                "patch_event_td_output: %s is not the shipped %d" % (name, value))
    if "pub const AnimType_ANIM_BEACON: AnimType = 79;" not in text:
        raise SystemExit("patch_event_td_output: ANIM_BEACON is not the shipped 79")
    if "pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;" not in text:
        raise SystemExit("patch_event_td_output: SDLG_OPTIONS is not the shipped 1")

    for needle, why in (
            ("pub struct EventClass {", "the EventClass struct is missing"),
            ("pub union anon_48 {", "the Data union is missing"),
            ("pub IsVisibleTarget: u32,", "SpecialClass::IsVisibleTarget is missing"),
            ("pub IsFromWChat: u32,", "SpecialClass::IsFromWChat is missing"),
            ("pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass)",
             "the SPECIAL constructor is missing"),
            ("pub unsafe fn construct_2(this: *mut Self,",
             "the type-only constructor is missing"),
            ("pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType, mut target: u16)",
             "the target constructor is missing"),
            ("pub unsafe fn construct_4(this: *mut Self, mut type_: EventClass_EventType, mut val: i32)",
             "the general-value constructor is missing"),
            ("pub unsafe fn construct_5(", "the navcom constructor is missing"),
            ("pub unsafe fn construct_6(", "the megamission constructor is missing"),
            ("pub unsafe fn construct_7(", "the specific constructor is missing"),
            ("pub unsafe fn construct_8(", "the place constructor is missing"),
            ("pub unsafe fn construct_9(", "the special-place constructor is missing"),
            ("pub unsafe fn construct_10(", "the animation constructor is missing"),
            ("pub unsafe fn Execute(this: *mut Self)", "Execute is missing"),
            ("pub static EventLength_46:", "EventLength is missing"),
            ("pub static EventNames_47:", "EventNames is missing"),
            ("As_Techno_41(", "As_Techno is missing"),
            ("Clicked_As_Target(", "Clicked_As_Target is missing"),
            ("Transmit_Message(", "Transmit_Message is missing")):
        if needle not in text:
            raise SystemExit("patch_event_td_output: " + why)


def fix_special_class(text: str) -> str:
    pattern = re.compile(
        r"#\[repr\(C\)\]\n#\[derive\(Copy, Clone, Default\)\]\n"
        r"pub struct SpecialClass \{.*?\n\}\n", re.S)
    text, count = pattern.subn(SPECIAL_CLASS, text, count=1)
    if count != 1:
        raise SystemExit("patch_event_td_output: the SpecialClass struct moved")

    # Shipped bit positions: IsVisibleTarget is the 9th bit (index 8),
    # IsFromWChat the 28th (index 27) of the declaration order.
    for field, shift, want in (("IsVisibleTarget", 8, 2), ("IsFromWChat", 27, 1)):
        old = ".%s" % field
        found = text.count(old)
        if found != want:
            raise SystemExit(
                "patch_event_td_output: the .%s accesses moved (%d)" % (field, found))
        text = text.replace(old, ".Bits & (1_u32 << %d)" % shift)
    return text


def fix_is_ally(text: str) -> str:
    # The translator double-negates the stub's null test in
    # `HouseClass::Is_Ally(HouseClass const *)`: `!house` became
    # `!(!(house).is_null())`, i.e. "house is not null", which rejects
    # every distinct house. Restore the shipped test.
    broken = ("if ((!(!(house).is_null())) || (((*house).Index) < (0)))"
              " || (((*house).Index) > (30)) {")
    fixed = ("if ((house).is_null() || (((*house).Index) < (0))"
             " || (((*house).Index) > (30))) {")
    if text.count(broken) != 1:
        raise SystemExit("patch_event_td_output: the Is_Ally null test moved")
    return text.replace(broken, fixed, 1)


def fix_execute_scope(text: str) -> str:
    # The shipped `char flip[128]` is declared in the RESPONSE_TIME case
    # and reused by the TIMING case (one switch scope in C++); the
    # translator scopes it to the first arm. Declare it in TIMING too.
    arm = "__v if __v == (EventClass_EventType_TIMING as i32) => {"
    if text.count(arm) != 1:
        raise SystemExit("patch_event_td_output: the TIMING arm moved")
    text = text.replace(
        arm, arm + "\n                    let mut flip: [c_char; 128] = [(0 as c_char); 128];", 1)

    # `house->Name` is a `char[]`; name the sprintf argument explicitly.
    old_arg = "((*house).Name.as_mut_ptr()).into()"
    if text.count(old_arg) != 1:
        raise SystemExit("patch_event_td_output: the Name sprintf argument moved")
    text = text.replace(old_arg, "CrtArg::Str((*house).Name.as_ptr())", 1)
    return text


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit("patch_event_td_output: the raft block is present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_event_td_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + DEFAULT_CONSTRUCT + "\n" + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_event_td_output: a libc or libcc2rs spelling survived")
    if ".IsVisibleTarget" in text or ".IsFromWChat" in text:
        raise SystemExit("patch_event_td_output: a widened SpecialClass field survived")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_event_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_event_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_event_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_shape(text)
    text = fix_special_class(text)
    text = fix_is_ally(text)
    text = fix_execute_scope(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_event_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
