#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `MissionClass` needs.

`TIBERIANDAWN/MISSION.CPP` is the mission state machine: the default
constructor, nineteen mission-delay stubs, `Set_Mission`/`Get_Mission`, the
mission AI switch, `Commence`/`Assign_Mission`, the two name conversions, the
override/restore pair, and the 22-slot `Missions` table. It includes the whole
object model through `function.h`; measured, the live lines reach only its base
`ObjectClass` (`AI` and `Strength`), the mission enum, the countdown timer, the
clock and `stricmp`. `missionstub.h` supplies exactly those.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The mission numbering.** `MISSION_NONE` -1, `MISSION_SLEEP` 0 through
   `MISSION_MISSILE` 21, `MISSION_COUNT` 22, `MISSION_FIRST` 0 -- read off
   `DEFINES.H:485-513`, including the Tiberian Dawn-only `MISSION_TIMED_HUNT`
   slot.
2. **The 22-slot name table**, in the shipped order: `"Selling"` at
   `MISSION_DECONSTRUCTION`, `"Area Guard"` at `MISSION_GUARD_AREA`,
   `"Timed Hunt"` at `MISSION_TIMED_HUNT`.
3. **The shipped clock.** Every mission stub answers `TICKS_PER_SECOND * 30` =
   450; `TICKS_PER_SECOND` is 15.
4. **The timer arithmetic** (`FTIMER.H:41-87`) and the four-byte counters.
5. **The shipped operation order** of `AI`: the base `ObjectClass::AI` first,
   then the `Timer.Expired() && Strength > 0` gate, then the switch with the
   `default`/`MISSION_STICKY`/`MISSION_SLEEP` arm answering `Mission_Sleep`.
6. `Commence` forces `Timer = 0` and `Status = 0`; `Assign_Mission` only
   queues when the mission differs and is not `MISSION_NONE`;
   `Override_Mission` suspends the queue when present, else the mission; and
   `Restore_Mission` clears the suspended slot.

Then it:

  * publishes the `MissionClass`/`TCountDownTimerClass` fields and methods the
    wrapper and the harness read;
  * restores the shipped default constructor the normaliser dropped (it
    arrives as a `DefaultConstructibleUnsafe` impl);
  * gives `Frame` and `stricmp` their definitions, and restores the base
    `ObjectClass` upcast in `AI`;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_mission_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped mission numbering, read off `DEFINES.H:485-513`.
MISSION_VALUES = (
    ("MISSION_NONE", -1),
    ("MISSION_SLEEP", 0),
    ("MISSION_ATTACK", 1),
    ("MISSION_MOVE", 2),
    ("MISSION_RETREAT", 3),
    ("MISSION_GUARD", 4),
    ("MISSION_STICKY", 5),
    ("MISSION_ENTER", 6),
    ("MISSION_CAPTURE", 7),
    ("MISSION_HARVEST", 8),
    ("MISSION_GUARD_AREA", 9),
    ("MISSION_RETURN", 10),
    ("MISSION_STOP", 11),
    ("MISSION_AMBUSH", 12),
    ("MISSION_HUNT", 13),
    ("MISSION_TIMED_HUNT", 14),
    ("MISSION_UNLOAD", 15),
    ("MISSION_SABOTAGE", 16),
    ("MISSION_CONSTRUCTION", 17),
    ("MISSION_DECONSTRUCTION", 18),
    ("MISSION_REPAIR", 19),
    ("MISSION_RESCUE", 20),
    ("MISSION_MISSILE", 21),
    ("MISSION_COUNT", 22),
    ("MISSION_FIRST", 0),
)

MISSION_STUBS = (
    "Mission_Sleep", "Mission_Ambush", "Mission_Attack", "Mission_Capture",
    "Mission_Guard", "Mission_Guard_Area", "Mission_Harvest", "Mission_Hunt",
    "Mission_Timed_Hunt", "Mission_Move", "Mission_Retreat", "Mission_Return",
    "Mission_Stop", "Mission_Unload", "Mission_Enter", "Mission_Construction",
    "Mission_Deconstruction", "Mission_Repair", "Mission_Missile",
)

# The shipped name table, verbatim from `MISSION.CPP`'s initialiser.
MISSION_NAMES = (
    "Sleep", "Attack", "Move", "Retreat", "Guard", "Sticky", "Enter",
    "Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush", "Hunt",
    "Timed Hunt", "Unload", "Sabotage", "Construction", "Selling", "Repair",
    "Rescue", "Missile",
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `MISSION.CPP` names `Frame` and `stricmp`, and `function.h`/`EXTERNS.H`
// supply them in the shipped tree. They are defined here so the shipped bodies
// keep their spelling; `lib.rs` drives the clock through the accessor below,
// and the C++ harness drives its own definition from
// `cpp/extracted/mission_td/missionstub.cpp`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:112`'s frame clock, the shipped four-byte `long`.
pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// The frame clock, as the shipped `cnc_long` global.
pub unsafe fn mission_td_frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)
}

/// The MSVC CRT `char` case-insensitive compare `Mission_From_Name` calls.
pub unsafe fn stricmp_2(a: *const c_char, b: *const c_char) -> i32 {
    crate::libcshim::cnc_strcasecmp(a, b)
}

/// The shipped default constructor the normaliser dropped (it arrived as a
/// `DefaultConstructibleUnsafe` impl). `MISSION.CPP:65-71`: the base
/// `ObjectClass` zeroes, then `Status = 0`, `Timer = 0`, and the three mission
/// slots at `MISSION_NONE`.
impl MissionClass {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).AICalls).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).Timer, 0);
        (*this).Status = 0 as c_char;
        TCountDownTimerClass::operator_assign_11(&raw mut (*this).Timer, 0);
        (*this).Mission = MissionType_MISSION_NONE;
        (*this).SuspendedMission = MissionType_MISSION_NONE;
        (*this).MissionQueue = MissionType_MISSION_NONE;
    }
}

impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            let mut value: MissionClass = std::mem::zeroed();
            MissionClass::construct(&raw mut value);
            value
        }
    }
}
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_mission_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in MISSION_VALUES:
        pattern = r"pub const MissionType_%s: MissionType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(
                r"pub const MissionType_%s: MissionType = ([^;]+);"
                % re.escape(name), text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_mission_td_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    # The two flattened classes carry exactly the reached fields at the
    # shipped widths.
    obj = struct_body(text, "ObjectClass")
    if not re.search(r"\n\s*pub Strength:\s*i16,", obj):
        raise SystemExit(
            "patch_mission_td_output: ObjectClass::Strength is not the shipped short")
    if not re.search(r"\n\s*pub AICalls:\s*i32,", obj):
        raise SystemExit(
            "patch_mission_td_output: the AI recorder is missing")

    timer = struct_body(text, "TCountDownTimerClass")
    for field in ("Started", "DelayTime"):
        if not re.search(r"\n\s*%s:\s*i32," % field, timer):
            raise SystemExit(
                "patch_mission_td_output: the timer's %s is not four bytes" % field)

    mission = struct_body(text, "MissionClass")
    for field, ty in (("Mission", "MissionType"), ("SuspendedMission", "MissionType"),
                      ("MissionQueue", "MissionType"), ("Status", "c_char"),
                      ("Timer", "TCountDownTimerClass")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), mission):
            raise SystemExit(
                "patch_mission_td_output: MissionClass::%s is not %s"
                % (field, ty))

    # Every mission stub answers the shipped `TICKS_PER_SECOND * 30`.
    for name in MISSION_STUBS:
        pattern = (r"unsafe fn %s\(&mut self\) -> i32 \{\s*return \(\(15\) \* \(30\)\);"
                   % re.escape(name))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_mission_td_output: `%s` is not the shipped 450" % name)

    # The shipped name table, in order.
    for name in MISSION_NAMES:
        if ('c"%s".as_ptr()' % name) not in text:
            raise SystemExit(
                "patch_mission_td_output: the mission name `%s` is missing" % name)
    if "[*const c_char; 22]" not in text:
        raise SystemExit(
            "patch_mission_td_output: the name table is not the shipped 22 slots")

    # The AI order and the shipped switch arms.
    for needle, why in (
            ("ObjectClass::AI((self as *mut MissionClass))",
             "the base AI call is missing"),
            ("TCountDownTimerClass::Expired(&raw const self.Timer)",
             "the timer expiry gate is missing"),
            ("(self.Strength as i32) > (0)",
             "the strength gate is missing"),
            ("MissionType_MISSION_STICKY",
             "the sticky arm is missing"),
            ("MissionType_MISSION_TIMED_HUNT",
             "the timed-hunt arm is missing"),
            ("MissionType_MISSION_RESCUE",
             "the rescue arm is missing"),
            ("self.Mission_Sleep()", "the default arm is missing"),
            ("self.Mission_Guard()", "the guard arm is missing"),
            ("self.Mission_Missile()", "the missile arm is missing")):
        if needle not in text:
            raise SystemExit(
                "patch_mission_td_output: " + why)

    # Commence / Assign_Mission / Override / Restore.
    for needle, why in (
            ("TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, 0)",
             "Commence does not reset the timer"),
            ("self.Status = (0 as c_char);",
             "Commence does not reset the status"),
            ("if ((order as i32) == (MissionType_MISSION_NONE as i32))",
             "Assign_Mission lost the none guard"),
            ("self.SuspendedMission = self.MissionQueue;",
             "Override_Mission lost the queued suspension"),
            ("self.SuspendedMission = self.Mission;",
             "Override_Mission lost the current suspension"),
            ("self.SuspendedMission = MissionType_MISSION_NONE;",
             "Restore_Mission lost the clear")):
        if needle not in text:
            raise SystemExit(
                "patch_mission_td_output: " + why)


def publish(text: str) -> str:
    timer = struct_body(text, "TCountDownTimerClass")
    new_timer = timer
    for field in ("Started", "DelayTime"):
        new_timer = re.sub(r"\n(\s*)%s:" % field,
                           r"\n\1pub %s:" % field, new_timer, count=1)
    if new_timer == timer:
        raise SystemExit(
            "patch_mission_td_output: the timer fields were already published or absent")
    text = text.replace(timer, new_timer)

    mission = struct_body(text, "MissionClass")
    new_mission = re.sub(r"\n(\s*)Timer:", r"\n\1pub Timer:", mission, count=1)
    if new_mission == mission:
        raise SystemExit(
            "patch_mission_td_output: the MissionClass timer was already published or absent")
    text = text.replace(mission, new_mission)

    # The mission methods the wrapper drives are private in the translation.
    for name in ("Set_Mission", "Get_Mission", "AI", "Commence",
                 "Assign_Mission", "Override_Mission", "Restore_Mission"):
        pattern = r"\nunsafe fn %s\(" % re.escape(name)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_mission_td_output: `%s` is missing" % name)
        text = re.sub(pattern, r"\npub unsafe fn %s(" % name, text, count=1)
    for name in MISSION_STUBS:
        pattern = r"\nunsafe fn %s\(" % re.escape(name)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_mission_td_output: `%s` is missing" % name)
        text = re.sub(pattern, r"\npub unsafe fn %s(" % name, text, count=1)
    return text


def fix_upcast(text: str) -> str:
    old = "ObjectClass::AI((self as *mut MissionClass))"
    new = "ObjectClass::AI((self as *mut MissionClass) as *mut ObjectClass)"
    if old not in text:
        raise SystemExit(
            "patch_mission_td_output: the base AI upcast was already restored or absent")
    return text.replace(old, new, 1)


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit(
            "patch_mission_td_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_mission_td_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_mission_td_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_mission_td_output: a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_mission_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_mission_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_mission_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = publish(text)
    text = fix_upcast(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_mission_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
