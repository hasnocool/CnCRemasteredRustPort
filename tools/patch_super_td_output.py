#!/usr/bin/env python3
"""Patch the cpp2rust output for ``super_td``.

``TIBERIANDAWN/SUPER.CPP`` is ``SuperClass``: the recharge state machine behind
every super weapon. Measured: 137 own live lines, one ``*Class``
(``SuperClass`` itself), and a closure of exactly five names -- ``VoxType``,
``TCountDownTimerClass``, ``Frame``, ``Speak`` and the two fixed-point scalers.
``tools/prepare_super_td.py`` supplies them and the translation that comes out
is the whole class; this post-pass only re-binds the two externals the stub
declares and publishes the private state the harness compares.

What the translation still needs, in the order this script does it:

1. **Assert the shape before rewriting.** Both structs, all ten members and the
   translated closure helpers must survive.
2. **Assert every shipped constant VALUE before any rewrite.**
   ``VOX_NONE`` is ``-1``; ``ANIMATION_STAGES`` is 102;
   ``Fixed_To_Cardinal``'s ``+ 0x80``, ``0xFF000000`` high-byte test and
   ``0xFFFF`` overflow answer; ``Cardinal_To_Fixed``'s zero-base pass-through
   and eight-bit shift; the ``OldStage`` sentinel ``-1``; the timer's
   non-negative clamp. A constant that disagrees is named and the script exits
   non-zero.
3. **Re-bind the two externals**: ``Frame``, the game clock the timer counts
   against, and ``Speak``, routed onto ``crate::fx_speak`` so the Rust half of
   the harness records the same announcements as the C++ half.
4. **Publish the private state** the differential harness reads:
   ``Is_Suspended``, ``Control_Time`` and ``Old_Stage``.

Usage: patch_super_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

MARKER = "pub static mut Frame_0:"

# The two externals the closure declares and the translation must define. The
# accessors are the harness's read surface, not new behaviour.
EXTERNALS = """
// ---------------------------------------------------------------------------
// The closure's external state. `Frame` is the shipped `extern long Frame`,
// pinned to `int32_t` in the stub, and `Speak` is the voice announcer the stub
// declares. Both are the fixture's on this side, exactly as
// `cpp/extracted/super_td/superstub.cpp` supplies them for the C++ side.
// ---------------------------------------------------------------------------

pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

unsafe fn Speak_4(voice: VoxType) {
    crate::fx_speak(voice)
}

// ---------------------------------------------------------------------------
// The private state the differential harness compares. These are reads of the
// shipped fields, nothing more.
// ---------------------------------------------------------------------------
impl SuperClass {
    pub unsafe fn Is_Suspended(this: *const Self) -> bool {
        return ((*this).IsSuspended != 0);
    }

    pub unsafe fn One_Time_Flag(this: *const Self) -> bool {
        return ((*this).IsOneTime != 0);
    }

    pub unsafe fn Control_Time(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(&raw const (*this).Control) });
    }

    pub unsafe fn Old_Stage(this: *const Self) -> i32 {
        return ((*this).OldStage);
    }
}
"""


def fail(why: str) -> None:
    raise SystemExit("patch_super_td_output: " + why)


def require(text: str, needle: str, name: str, detail: str) -> None:
    if needle not in text:
        fail("`%s` disagrees with the shipped Tiberian Dawn value -- expected "
             "%s, and the translation does not carry it" % (name, detail))


def assert_shape(text: str) -> None:
    for marker in ("pub struct SuperClass {", "pub struct TCountDownTimerClass {"):
        if marker not in text:
            fail("`%s` is missing" % marker[4:-2])
    for method in ("construct", "Suspend", "Enable", "Remove", "Recharge",
                   "Discharged", "AI", "Anim_Stage", "Impatient_Click",
                   "Forced_Charge", "Is_Ready", "Is_Present", "Is_One_Time",
                   "Get_Recharge_Time"):
        if not re.search(r"fn %s\(" % method, text):
            fail("the SuperClass method `%s` is missing" % method)
    for name in ("Fixed_To_Cardinal_1", "Cardinal_To_Fixed_2"):
        if not re.search(r"fn %s\(" % name, text):
            fail("the closure function `%s` is missing" % name)
    for field in ("IsPresent", "IsOneTime", "IsReady", "IsSuspended", "Control",
                  "OldStage", "SuspendTime", "VoxRecharge", "VoxCharging",
                  "VoxImpatient", "VoxSuspend", "RechargeTime"):
        if not re.search(r"\n    %s:" % field, text):
            fail("the SuperClass member `%s` is missing" % field)


def assert_shipped_values(text: str) -> None:
    # DEFINES.H's `VOX_NONE=-1` and the class's public ANIMATION_STAGES 102.
    require(text, "pub const VoxType_VOX_NONE: VoxType = -1;", "VOX_NONE",
            "the shipped -1")
    require(text, "pub const anon_3_ANIMATION_STAGES: anon_3 = 102;",
            "ANIMATION_STAGES", "the shipped 102")

    # JSHELL.H's `Fixed_To_Cardinal`: low half of the product, + 0x80, the
    # `test eax,0FF000000h` answer 0xFFFF, else >> 8.
    require(text, "(product).wrapping_add((128_u32 as u32))",
            "Fixed_To_Cardinal STEP", "the shipped `add eax,080h`")
    require(text, "4278190080_u32", "Fixed_To_Cardinal MASK",
            "the shipped `test eax,0FF000000h`")
    require(text, "return (65535_u32);", "Fixed_To_Cardinal OVERFLOW",
            "the shipped 0xFFFF answer")
    require(text, ">> (8)", "Fixed_To_Cardinal SHIFT",
            "the shipped `shr eax,8`")

    # JSHELL.H's `Cardinal_To_Fixed`: base zero returns the cardinal unchanged,
    # otherwise (cardinal << 8) / base.
    require(text, "if ((base) == (0_u32)) {", "Cardinal_To_Fixed ZERO GUARD",
            "the shipped `or ebx,ebx; jz fini` pass-through")
    require(text, "value <<= 8;", "Cardinal_To_Fixed SHIFT",
            "the shipped `shl eax,8`")

    # The constructor's and Recharge's sentinels.
    require(text, "(*this).OldStage = -1_i32;", "OldStage SENTINEL",
            "the shipped -1")
    require(text, "(*this).IsSuspended = (false as u32);", "Recharge CLEAR",
            "the shipped `IsSuspended = false`")

    # FTIMER.H's non-negative clamp.
    require(text, "if ((remain) < (0)) {", "Timer CLAMP",
            "the shipped `if (remain < 0) remain = 0;`")


def append_externals(text: str) -> str:
    if MARKER in text:
        fail("the externals block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        fail("the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + EXTERNALS + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        fail("a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        fail("a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                fail("the braces do not balance")
    if depth != 0:
        fail("the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_super_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_shape(text)
    assert_shipped_values(text)
    text = append_externals(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_super_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
