#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `MissionClass` needs.

`REDALERT/MISSION.CPP` is `MissionClass` plus `MissionControlClass`: the
rtti/id constructor, eighteen mission-delay stubs, the accessors, the mission
AI switch, the queue/override pair, the recruitable test, and the
mission-control constructor/name/INI reader. It includes the whole object model
through `function.h`; measured, the live lines reach only `ObjectClass`
(RTTI/`What_Am_I`, `Height`, `Strength` and the base `AI` call), `CCINIClass`'s
three readers, the enums, `fixed`, the `Missions` and `MissionControl` tables,
`Frame` and `stricmp`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The mission numbering.** `MISSION_NONE` -1, `MISSION_SLEEP` 0 through
   `MISSION_MISSILE` 21, then the Red Alert-only `MISSION_HARMLESS` 22 and
   `MISSION_COUNT` 23 -- read off `DEFINES.H:485-513`.
2. **The rtti numbering** (`DEFINES.H:421-456`): `RTTI_NONE` 0,
   `RTTI_INFANTRY` 13, `RTTI_UNIT` 28, `RTTI_VESSEL` 30, `RTTI_COUNT` 32.
3. **The shipped clock.** Every mission stub answers `TICKS_PER_SECOND * 30`
   = 450; `Normal_Delay`/`AA_Delay` are `TICKS_PER_MINUTE * Rate`.
4. **The timer arithmetic**: `Value = DelayTime - (Frame - Started)`, clamped
   at zero, four-byte counters.
5. **The shipped operation order** of `AI`: the base `ObjectClass::AI`, the
   infantry/unit/vessel + `Height > 0` paralysis return, then the
   `Timer == 0 && Strength > 0` gate, then the switch with the
   `HARMLESS`/`SLEEP` and `QMOVE`/`MOVE` pairs and the `default` arm.
6. `Commence` forces `Timer = 0` and `Status = 0`; `Assign_Mission` maps
   `MISSION_QMOVE` to `MISSION_MOVE` before the difference test;
   `Override_Mission` suspends the queue when present, else the mission.
7. **`MissionControlClass::Read_INI`**: the presence test, the six boolean
   readers, the two fixed readers, and `AARate == 0` falling back to `Rate`.

Then it:

  * publishes the `MissionClass`/`CDTimerClass` fields and methods the wrapper
    and the harness read;
  * restores the base `ObjectClass` construction the translator dropped, and
    the base upcasts in `AI`;
  * restores the shipped `MissionControlClass` default constructor (it arrived
    as a `DefaultConstructibleUnsafe` impl and the normaliser zeroed it);
  * defines `Frame`, `stricmp`, the 23-slot `Missions` table and the
    23-slot `MissionControl` table with the shipped defaults;
  * gives `CCINIClass`'s three readers their fixture bodies, matching the C++
    stub's table;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_mission_output.py IN.rs OUT.rs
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
    ("MISSION_QMOVE", 3),
    ("MISSION_RETREAT", 4),
    ("MISSION_GUARD", 5),
    ("MISSION_STICKY", 6),
    ("MISSION_ENTER", 7),
    ("MISSION_CAPTURE", 8),
    ("MISSION_HARVEST", 9),
    ("MISSION_GUARD_AREA", 10),
    ("MISSION_RETURN", 11),
    ("MISSION_STOP", 12),
    ("MISSION_AMBUSH", 13),
    ("MISSION_HUNT", 14),
    ("MISSION_UNLOAD", 15),
    ("MISSION_SABOTAGE", 16),
    ("MISSION_CONSTRUCTION", 17),
    ("MISSION_DECONSTRUCTION", 18),
    ("MISSION_REPAIR", 19),
    ("MISSION_RESCUE", 20),
    ("MISSION_MISSILE", 21),
    ("MISSION_HARMLESS", 22),
    ("MISSION_COUNT", 23),
    ("MISSION_FIRST", 0),
)

RTTI_VALUES = (
    ("RTTI_NONE", 0),
    ("RTTI_INFANTRY", 13),
    ("RTTI_UNIT", 28),
    ("RTTI_VESSEL", 30),
    ("RTTI_COUNT", 32),
)

MISSION_STUBS = (
    "Mission_Sleep", "Mission_Ambush", "Mission_Attack", "Mission_Capture",
    "Mission_Guard", "Mission_Guard_Area", "Mission_Harvest", "Mission_Hunt",
    "Mission_Move", "Mission_Retreat", "Mission_Return", "Mission_Stop",
    "Mission_Unload", "Mission_Enter", "Mission_Construction",
    "Mission_Deconstruction", "Mission_Repair", "Mission_Missile",
)

# The shipped name table, verbatim from `CONST.CPP:80-103`.
MISSION_NAMES = (
    "Sleep", "Attack", "Move", "QMove", "Retreat", "Guard", "Sticky",
    "Enter", "Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush",
    "Hunt", "Unload", "Sabotage", "Construction", "Selling", "Repair",
    "Rescue", "Missile", "Harmless",
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `MISSION.CPP` names `Frame`, `stricmp`, the `Missions` name table and the
// `MissionControl` table, and `function.h`/`EXTERNS.H`/`CONST.CPP`/
// `GLOBALS.CPP` supply them in the shipped tree. They are defined here so the
// shipped bodies keep their spelling; `lib.rs` drives the clock and the INI
// fixture through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/mission/missionstub.cpp`.
// ---------------------------------------------------------------------------

/// `JSHELL.H:342`'s frame clock, the shipped four-byte `long`.
pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// The frame clock, as the shipped `cnc_long` global.
pub unsafe fn mission_frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)
}

/// The MSVC CRT `char` case-insensitive compare `Mission_From_Name` calls.
pub unsafe fn stricmp_8(a: *const c_char, b: *const c_char) -> i32 {
    crate::libcshim::cnc_strcasecmp(a, b)
}

/// `EXTERNS.H:367` / `CONST.CPP:80-103`: the 23-slot mission-name table.
pub static mut Missions_6: std::cell::LazyCell<[*const c_char; 23]> =
    std::cell::LazyCell::new(|| [
        c"Sleep".as_ptr(),
        c"Attack".as_ptr(),
        c"Move".as_ptr(),
        c"QMove".as_ptr(),
        c"Retreat".as_ptr(),
        c"Guard".as_ptr(),
        c"Sticky".as_ptr(),
        c"Enter".as_ptr(),
        c"Capture".as_ptr(),
        c"Harvest".as_ptr(),
        c"Area Guard".as_ptr(),
        c"Return".as_ptr(),
        c"Stop".as_ptr(),
        c"Ambush".as_ptr(),
        c"Hunt".as_ptr(),
        c"Unload".as_ptr(),
        c"Sabotage".as_ptr(),
        c"Construction".as_ptr(),
        c"Selling".as_ptr(),
        c"Repair".as_ptr(),
        c"Rescue".as_ptr(),
        c"Missile".as_ptr(),
        c"Harmless".as_ptr(),
    ]);

/// `GLOBALS.CPP:222`'s mission-control table, each slot at the shipped
/// `MissionControlClass` defaults.
pub static mut MissionControl_7: std::cell::LazyCell<[MissionControlClass; 23]> =
    std::cell::LazyCell::new(|| unsafe {
        let mut table: [MissionControlClass; 23] = std::mem::zeroed();
        let mut index = 0;
        while index < 23 {
            MissionControlClass::construct(&raw mut table[index]);
            index += 1;
        }
        table
    });

/// `MISSION.CPP:500-512`: the shipped `MissionControlClass` default
/// constructor the normaliser dropped.
impl MissionControlClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Mission = MissionType_MISSION_NONE;
        (*this).set_IsNoThreat(0);
        (*this).set_IsZombie(0);
        (*this).set_IsRecruitable(1);
        (*this).set_IsParalyzed(0);
        (*this).set_IsRetaliate(1);
        (*this).set_IsScatter(1);
        fixed::construct_3(&raw mut (*this).Rate, c".016".as_ptr());
        fixed::construct_3(&raw mut (*this).AARate, c".016".as_ptr());
    }
}

/// The three `CCINIClass` readers `Read_INI` reaches. The table is the
/// fixture; the readers keep the shipped semantics. The C++ side is
/// `cpp/extracted/mission/missionstub.cpp`.
impl CCINIClass {
    pub unsafe fn Is_Present(
        _this: *const Self,
        section: *const c_char,
        entry: *const c_char,
    ) -> bool {
        crate::ini_is_present(section, entry)
    }

    pub unsafe fn Get_Bool(
        _this: *const Self,
        section: *const c_char,
        entry: *const c_char,
        defvalue: bool,
    ) -> bool {
        crate::ini_get_bool(section, entry, defvalue)
    }

    pub unsafe fn Get_Fixed(
        _this: *const Self,
        ret: *mut fixed,
        section: *const c_char,
        entry: *const c_char,
        defvalue: *const fixed,
    ) {
        crate::ini_get_fixed(section, entry, defvalue, ret)
    }
}
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_mission_output: the %s struct is missing" % name)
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
                "patch_mission_output: %s is %s, the shipped value is %d"
                % (name, seen, value))
    for name, value in RTTI_VALUES:
        pattern = r"pub const RTTIType_%s: RTTIType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(
                r"pub const RTTIType_%s: RTTIType = ([^;]+);"
                % re.escape(name), text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_mission_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    fixed = struct_body(text, "fixed")
    if not re.search(r"\n\s*pub Raw:\s*u32,", fixed):
        raise SystemExit(
            "patch_mission_output: fixed is not the 16.16 raw word")
    if "pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32" not in text:
        raise SystemExit(
            "patch_mission_output: the fixed integer product is missing")
    if "pub unsafe fn operator_eq_9(this: *const Self, mut rvalue: i32) -> bool" not in text:
        raise SystemExit(
            "patch_mission_output: the fixed zero comparison is missing")
    if "cnc_atoi(fracpart)" not in text or "wrapping_div((base as u64))" not in text:
        raise SystemExit(
            "patch_mission_output: the fixed ASCII fraction parse is missing")

    timer = struct_body(text, "CDTimerClass_FrameTimerClass_")
    for field, ty in (("Timer", "FrameTimerClass"), ("Started", "u32"),
                      ("DelayTime", "u32"), ("WasStarted", "bool")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), timer):
            raise SystemExit(
                "patch_mission_output: the timer's %s is not %s" % (field, ty))

    obj = struct_body(text, "ObjectClass")
    for field, ty in (("RTTI", "RTTIType"), ("Height", "i32"),
                      ("Strength", "i16"), ("AICalls", "i32")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), obj):
            raise SystemExit(
                "patch_mission_output: ObjectClass::%s is not %s" % (field, ty))

    mission = struct_body(text, "MissionClass")
    for field, ty in (("Mission", "MissionType"),
                      ("SuspendedMission", "MissionType"),
                      ("MissionQueue", "MissionType"),
                      ("Status", "i32"),
                      ("Timer", "CDTimerClass_FrameTimerClass_")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), mission):
            raise SystemExit(
                "patch_mission_output: MissionClass::%s is not %s"
                % (field, ty))

    control = struct_body(text, "MissionControlClass")
    # The six `MISSION.H` flags share one packed word (see the
    # --bitfields manifest in prepare_mission.py).
    for field, ty in (("Mission", "MissionType"), ("Bits", "u32"),
                      ("Rate", "fixed"), ("AARate", "fixed")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), control):
            raise SystemExit(
                "patch_mission_output: MissionControlClass::%s is not %s"
                % (field, ty))

    # --- packed MISSION.H bitfield word guards -----------------------------
    for acc in ("get_IsNoThreat", "set_IsNoThreat", "get_IsZombie",
                "set_IsZombie", "get_IsRecruitable", "set_IsRecruitable",
                "get_IsParalyzed", "set_IsParalyzed", "get_IsRetaliate",
                "set_IsRetaliate", "get_IsScatter", "set_IsScatter"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_mission_output: the bitfield accessor %s is missing" % acc)
    if re.search(r"\n\s*(?:pub )?Is(?:NoThreat|Zombie|Recruitable|Paralyzed|Retaliate|Scatter)\s*:", control):
        raise SystemExit(
            "patch_mission_output: MissionControlClass still declares a flag unpacked")

    # Every mission stub answers the shipped `TICKS_PER_SECOND * 30`.
    for name in MISSION_STUBS:
        pattern = (r"unsafe fn %s\(&mut self\) -> i32 \{\s*return \(\(15\) \* \(30\)\);"
                   % re.escape(name))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_mission_output: `%s` is not the shipped 450" % name)

    # The delay helpers are `TICKS_PER_MINUTE * fixed`.
    for needle in ("operator_mul_2(((15) * (60)), &(*this).Rate)",
                   "operator_mul_2(((15) * (60)), &(*this).AARate)"):
        if needle not in text:
            raise SystemExit(
                "patch_mission_output: the delay helper `%s` is missing" % needle)

    # The AI order and the shipped switch arms.
    for needle, why in (
            ("ObjectClass::AI((self as *mut MissionClass))",
             "the base AI call is missing"),
            ("ObjectClass::What_Am_I((self as *mut MissionClass))",
             "the paralysis RTTI test is missing"),
            ("(self.Height) > (0)",
             "the paralysis height test is missing"),
            ("CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Timer)",
             "the timer zero test is missing"),
            ("(self.Strength as i32) > (0)",
             "the strength gate is missing"),
            ("MissionType_MISSION_HARMLESS",
             "the harmless arm is missing"),
            ("MissionType_MISSION_QMOVE",
             "the queue-move arm is missing"),
            ("self.Mission_Move()", "the move arm is missing"),
            ("self.Mission_Sleep()", "the default arm is missing")):
        if needle not in text:
            raise SystemExit("patch_mission_output: " + why)

    # Commence / Assign_Mission / Override / Restore.
    for needle, why in (
            ("CDTimerClass_FrameTimerClass_::construct_1(&raw mut _arg0, 0_u32)",
             "Commence does not reset the timer"),
            ("self.Status = 0;",
             "Commence does not reset the status"),
            ("if ((order as i32) == (MissionType_MISSION_QMOVE as i32))",
             "Assign_Mission lost the QMOVE translation"),
            ("self.SuspendedMission = self.MissionQueue;",
             "Override_Mission lost the queued suspension"),
            ("self.SuspendedMission = self.Mission;",
             "Override_Mission lost the current suspension"),
            ("self.SuspendedMission = MissionType_MISSION_NONE;",
             "Restore_Mission lost the clear")):
        if needle not in text:
            raise SystemExit("patch_mission_output: " + why)

    # The recruitable test indexes the table (packed accessor form).
    if "MissionControl_7" not in text or ".get_IsRecruitable()" not in text:
        raise SystemExit(
            "patch_mission_output: the recruitable table test is missing")

    # The INI reader's shipped operations.
    for needle, why in (
            ("CCINIClass::Is_Present(", "the presence test is missing"),
            ("CCINIClass::Get_Bool(", "the boolean reader is missing"),
            ("CCINIClass::Get_Fixed(", "the fixed reader is missing"),
            ('c"NoThreat".as_ptr()', "NoThreat is missing"),
            ('c"Zombie".as_ptr()', "Zombie is missing"),
            ('c"Recruitable".as_ptr()', "Recruitable is missing"),
            ('c"Paralyzed".as_ptr()', "Paralyzed is missing"),
            ('c"Retaliate".as_ptr()', "Retaliate is missing"),
            ('c"Scatter".as_ptr()', "Scatter is missing"),
            ('c"Rate".as_ptr()', "Rate is missing"),
            ('c"AARate".as_ptr()', "AARate is missing"),
            ("fixed::operator_eq_9(&raw const (*this).AARate, 0)",
             "the AARate zero fallback is missing")):
        if needle not in text:
            raise SystemExit("patch_mission_output: " + why)


def publish(text: str) -> str:
    mission = struct_body(text, "MissionClass")
    new_mission = re.sub(r"\n(\s*)Timer:", r"\n\1pub Timer:", mission, count=1)
    if new_mission == mission:
        raise SystemExit(
            "patch_mission_output: the MissionClass timer was already published or absent")
    text = text.replace(mission, new_mission)

    for name in ("Set_Mission", "Get_Mission", "AI", "Commence",
                 "Assign_Mission", "Override_Mission", "Restore_Mission"):
        pattern = r"\nunsafe fn %s\(" % re.escape(name)
        if not re.search(pattern, text):
            raise SystemExit("patch_mission_output: `%s` is missing" % name)
        text = re.sub(pattern, r"\npub unsafe fn %s(" % name, text, count=1)
    for name in MISSION_STUBS:
        pattern = r"\nunsafe fn %s\(" % re.escape(name)
        if not re.search(pattern, text):
            raise SystemExit("patch_mission_output: `%s` is missing" % name)
        text = re.sub(pattern, r"\npub unsafe fn %s(" % name, text, count=1)
    return text


def fix_upcasts(text: str) -> str:
    replacements = (
        ("ObjectClass::AI((self as *mut MissionClass))",
         "ObjectClass::AI((self as *mut MissionClass) as *mut ObjectClass)"),
        ("ObjectClass::What_Am_I((self as *mut MissionClass))",
         "ObjectClass::What_Am_I((self as *mut MissionClass) as *const ObjectClass)"),
    )
    for old, new in replacements:
        if old not in text:
            raise SystemExit(
                "patch_mission_output: the base upcast `%s` was already restored or absent"
                % old)
        text = text.replace(old, new)
    return text


def fix_rate_default(text: str) -> str:
    # cpp2rust wrote the `fixed` default-value copy as a reference to a
    # function expecting the value. The shipped call passes `Rate` by value.
    old = "std::ptr::write(&raw mut _defvalue, &(*this).Rate);;"
    new = "std::ptr::write(&raw mut _defvalue, std::ptr::read(&(*this).Rate));"
    if old not in text:
        raise SystemExit(
            "patch_mission_output: the Rate default copy is absent or changed")
    text = text.replace(old, new, 1)

    # The `AARate == 0` fallback copies `Rate` through a raw pointer; the
    # shipped assignment copies the value.
    old = "(*this).AARate = *_rvalue;"
    new = "(*this).AARate = std::ptr::read(_rvalue);"
    if old not in text:
        raise SystemExit(
            "patch_mission_output: the AARate fallback copy is absent or changed")
    return text.replace(old, new, 1)


def restore_base_construction(text: str) -> str:
    # `MissionClass(RTTIType, int)` chains `ObjectClass(rtti, id)`; the
    # translator wrote only the derived fields.
    # The `MissionClass` impl is the one whose body writes the mission slots;
    # `ObjectClass` has a `construct_2` with the same signature and must not be
    # touched.
    marker = ("pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, "
              "mut id: i32) {\n        (&raw mut (*this).Mission).write("
              "MissionType_MISSION_NONE);")
    if marker not in text:
        raise SystemExit(
            "patch_mission_output: MissionClass::construct_2 is missing")
    text = text.replace(
        marker,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, "
        "mut id: i32) {\n        ObjectClass::construct_2((this as *mut "
        "MissionClass) as *mut ObjectClass, rtti, id);\n        (&raw mut "
        "(*this).Mission).write(MissionType_MISSION_NONE);",
        1)
    # The `NoInitClass` constructor chains `ObjectClass(x)`.
    marker = ("pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {"
              "\n        (&raw mut (*this).Mission).write(0_i8);")
    if marker not in text:
        raise SystemExit(
            "patch_mission_output: MissionClass::construct_1 is missing")
    text = text.replace(
        marker,
        "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {"
        "\n        ObjectClass::construct_1((this as *mut MissionClass) as "
        "*mut ObjectClass, x);\n        (&raw mut (*this).Mission).write(0_i8);",
        1)
    return text


def restore_control_default(text: str) -> str:
    old = """impl Default for MissionControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionControlClass = std::mem::zeroed();

                __v
            }
        }
    }
}"""
    new = """impl Default for MissionControlClass {
    fn default() -> Self {
        unsafe {
            let mut value: MissionControlClass = std::mem::zeroed();
            MissionControlClass::construct(&raw mut value);
            value
        }
    }
}"""
    if old not in text:
        raise SystemExit(
            "patch_mission_output: the zeroed MissionControlClass default is absent")
    return text.replace(old, new, 1)


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit("patch_mission_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_mission_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_mission_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_mission_output: a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_mission_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_mission_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_mission_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = publish(text)
    text = fix_upcasts(text)
    text = fix_rate_default(text)
    text = restore_base_construction(text)
    text = restore_control_default(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_mission_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
