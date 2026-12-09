#!/usr/bin/env python3
"""Apply the closure-specific fixes the `SuperClass` translation needs.

`REDALERT/SUPER.CPP` defines one super weapon's charge state. The extraction
narrows the umbrella to `superstub.h` -- the frame clock, the countdown timer,
`VoxType`, the `fixed` number `Anim_Stage` builds, `min`, and the voice sink --
so the translated bodies are the shipped bodies and almost nothing needs
rewriting. What the post-pass still does:

1. **Publishes the state the wrapper and the harness read.** cpp2rust leaves
   every field private; the crate reads the four flags, the timer, the stage and
   the recharge time. The countdown timer's four fields and `fixed`'s `Raw` are
   published for the same reason.
2. **Makes the private `Recharge` reachable.** It is private in the shipped
   class, but the differential harness drives it directly (its C++ half does so
   through `#define private public`).
3. **Routes the voice recorder onto the crate.** The stub's `Speak` is
   observability, not shipped state: the Rust half writes `crate::speak` and
   the C++ half the recorder in `superstub.cpp`, so the two recorders can be
   reset independently and compared. The generated copy of the recorder's
   static goes.
4. **Restores the copy the shipped `operator *` makes.** cpp2rust lowers
   `fixed(*this) *= rvalue` to a write through the `*const Self` it was
   handed -- it mutates the caller's object instead of a copy. The shipped
   friend returns a copy's value and leaves its argument alone, so the copy is
   spelled out.
5. **Restores the header's default constructor.** The normaliser drops the
   `DefaultConstructibleUnsafe` impl and leaves a zeroed body; the header's
   `SuperClass(void) : Control(NoInitClass()) {}` is the no-init constructor,
   which the stub spells deterministically.

The pinned values are asserted before any rewrite: `VoxType` stays
`char`-sized, `ANIMATION_STAGES` is 54, the stopped-timer sentinel is
`0xFFFFFFFF`, and the timer's `Started`/`DelayTime` stay 32 bits -- the shipped
Win32 `unsigned long`.

Usage: patch_super_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = {
    "pub struct SuperClass {": (
        "IsPowered", "IsPresent", "IsOneTime", "IsReady", "Control", "OldStage",
        "VoxRecharge", "VoxCharging", "VoxImpatient", "VoxSuspend",
        "RechargeTime",
    ),
    "pub struct CDTimerClass_FrameTimerClass_ {": (
        "Timer", "Started", "DelayTime", "WasStarted",
    ),
    "pub struct fixed {": ("Raw",),
}

# The fields in the shipped order; a reordering would change a copied object's
# meaning, so it is asserted rather than repaired.
SUPER_FIELDS = ("IsPowered", "IsPresent", "IsOneTime", "IsReady", "Control",
                "OldStage", "VoxRecharge", "VoxCharging", "VoxImpatient",
                "VoxSuspend", "RechargeTime")

MEMBERS = (
    "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass)",
    "pub unsafe fn construct_2(",
    "pub unsafe fn Is_Ready(",
    "pub unsafe fn Is_Present(",
    "pub unsafe fn Is_One_Time(",
    "pub unsafe fn Is_Powered(",
    "pub unsafe fn Get_Recharge_Time(",
    "pub unsafe fn Suspend(",
    "pub unsafe fn Enable(",
    "pub unsafe fn Remove(",
    "unsafe fn Recharge(",
    "pub unsafe fn Discharged(",
    "pub unsafe fn AI(",
    "pub unsafe fn Anim_Stage(",
    "pub unsafe fn Impatient_Click(",
    "pub unsafe fn Forced_Charge(",
)

CLOSURE = (
    "pub struct NoInitClass {}",
    "pub struct FrameTimerClass {}",
    "pub struct CDTimerClass_FrameTimerClass_ {",
    "    pub unsafe fn Value(this: *const Self) -> u32",
    "pub unsafe fn Stop(",
    "pub unsafe fn Start(",
    "pub unsafe fn Is_Active(",
    "pub type VoxType = c_char;",
    "pub const VoxType_VOX_NONE: VoxType = -1;",
    "pub const anon_4_ANIMATION_STAGES: anon_4 = 54;",
    "pub struct fixed {",
    "pub unsafe fn operator_mul_assign(",
    "pub unsafe fn operator_mul(",
    "pub unsafe fn operator_mul_2(",
    "pub unsafe fn min_3(",
)

DEFAULT_BLOCK = '''impl Default for SuperClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}'''

DEFAULT_BODY = '''impl Default for SuperClass {
    /// The header's `SuperClass(void) : Control(NoInitClass()) {}`.
    ///
    /// The shipped spelling runs the no-initialisation constructor of the
    /// countdown timer and leaves the flag fields alone. `superstub.h`'s
    /// no-init constructor is deterministic (it zeroes the timer's storage),
    /// so the writer's state here is the state the stub defines -- which is
    /// exactly what `construct_1` writes.
    fn default() -> Self {
        unsafe {
            let mut value: SuperClass = std::mem::zeroed();
            SuperClass::construct_1(&raw mut value, &NoInitClass::default());
            value
        }
    }
}'''

MUL_BLOCK = '''    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }'''

MUL_BODY = '''    /// `fixed(*this) *= rvalue`, on a copy: the shipped friend returns the
    /// copy's value and leaves `*this` untouched. cpp2rust's lowering wrote
    /// through the `*const` it was handed, which would mutate the argument.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }'''


def assert_shape(text: str) -> None:
    for marker in CLOSURE + MEMBERS:
        if marker not in text:
            raise SystemExit(
                "patch_super_output: the translation is missing %r" % marker)

    # The shipped order, field for field.
    start = text.index("pub struct SuperClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    names = [m.group(1) for m in re.finditer(r"\n    (\w+):", body)]
    if tuple(names) != SUPER_FIELDS:
        raise SystemExit(
            "patch_super_output: SuperClass's fields are %r, not the shipped %r"
            % (tuple(names), SUPER_FIELDS))

    # Pinned widths and values. The timer is the shipped Win32 `unsigned long`.
    for field in ("Started: u32,", "DelayTime: u32,"):
        if field not in text:
            raise SystemExit(
                "patch_super_output: the timer's %r is not 32 bits" % field)
    for widened in ("Started: u64,", "DelayTime: u64,"):
        if widened in text:
            raise SystemExit(
                "patch_super_output: the timer carries a 64-bit %r" % widened)
    if "4294967295_u32" not in text:
        raise SystemExit(
            "patch_super_output: the stopped-timer sentinel 0xFFFFFFFF is gone")
    if "pub const anon_4_ANIMATION_STAGES: anon_4 = 54;" not in text:
        raise SystemExit(
            "patch_super_output: ANIMATION_STAGES is not the shipped 54")
    if "(((1) << (16)) as u32)" not in text:
        raise SystemExit("patch_super_output: fixed's PRECISION is not 1 << 16")
    if ">> (1)) as u64)" not in text:
        raise SystemExit(
            "patch_super_output: fixed's conversion no longer rounds with "
            "(PRECISION>>1)")


def publish_fields(text: str) -> str:
    for marker, names in PUBLISHED.items():
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in names:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    for name in PUBLISHED["pub struct SuperClass {"][1]:
        if re.search(r"\n\s+%s:" % re.escape(name), text):
            raise SystemExit(
                "patch_super_output: %r is still private" % name)
    return text


def expose_recharge(text: str) -> str:
    if "unsafe fn Recharge(" not in text:
        raise SystemExit(
            "patch_super_output: `Recharge` is not present to publish")
    return text.replace("unsafe fn Recharge(", "pub unsafe fn Recharge(", 1)


def route_recorder(text: str) -> str:
    """Point `Speak` at the crate and drop the generated recorder's static."""
    start = text.index("struct Super_Last_Speak_6_SyncCell")
    start = text.rindex("/// `Send + Sync`", 0, start)
    # The block runs from the doc comment to the `Speak_5` definition.
    end = text.index("pub unsafe fn Speak_5")
    text = text[:start] + text[end:]
    text = text.replace(
        "pub unsafe fn Speak_5(mut voice: VoxType) {\n"
        "    (*Super_Last_Speak_6_get_mut()) = (voice as i32);\n"
        "}",
        "/// The EVA voice the unit spoke. `crate::speak` is the Rust half's\n"
        "/// recorder; the shipped `Speak` hands the voice to the audio system.\n"
        "pub unsafe fn Speak_5(mut voice: VoxType) {\n"
        "    crate::speak(voice);\n"
        "}")
    text = re.sub(r"\n\s*\*Super_Last_Speak_6_get\(\);", "", text)
    if "Super_Last_Speak" in text:
        raise SystemExit(
            "patch_super_output: the generated recorder's static was not "
            "removed")
    if "crate::speak(voice)" not in text:
        raise SystemExit(
            "patch_super_output: `Speak` was not routed to crate::speak")
    return text


def restore_copy_multiplication(text: str) -> str:
    if MUL_BLOCK not in text:
        raise SystemExit(
            "patch_super_output: the multiplication's lowered shape changed")
    return text.replace(MUL_BLOCK, MUL_BODY, 1)


def restore_default_constructor(text: str) -> str:
    if DEFAULT_BLOCK not in text:
        raise SystemExit(
            "patch_super_output: the default constructor's lowered shape "
            "changed")
    return text.replace(DEFAULT_BLOCK, DEFAULT_BODY, 1)


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_super_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = publish_fields(text)
    text = expose_recharge(text)
    text = route_recorder(text)
    text = restore_copy_multiplication(text)
    text = restore_default_constructor(text)

    if text.count("{") != text.count("}"):
        raise SystemExit(
            "patch_super_output: unbalanced braces (%d open, %d close)"
            % (text.count("{"), text.count("}")))
    if "libc::" in text or "libcc2rs" in text or "std::cell::LazyCell" in text:
        raise SystemExit(
            "patch_super_output: a dependency on the C shim survived")
    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
