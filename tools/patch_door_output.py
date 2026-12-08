#!/usr/bin/env python3
"""Apply the closure-specific fixes the `DoorClass` translation needs.

`REDALERT/DOOR.CPP` is a door's state machine — closed, opening, open, closing —
driven by a `StageClass` that counts frames. `tools/prepare_door.py` gets it as
far as compiling C++ by routing the umbrella at `doorstub.h` (which supplies
`FrameTimerClass` and the `Frame` global that `JSHELL.H` reaches `<conio.h>`
for) **and repairing the C++ defect in `FTIMER.H` that used to block it.**
Measured: 18 errors to 0, by qualifying exactly the 16 lines the compiler names.

What the translation still needs is small:

1. **The base's fields, hoisted to the derived's offset zero.** The stage's timer
   is a `CDTimerClass<BasicTimerClass<FrameTimerClass>>`, and the module reads
   `Control.Stage`, `Control.Rate` and the timer's value — all members of the
   stage, which is a member of the door. That is a member, not a base, so no
   flattening is needed; what is needed is that the wrapper can reach them.
2. **Every field published.** cpp2rust leaves them private, and the wrapper
   reads the door's state, the stage count, the timer's value and the redraw
   flag.
3. **`Frame` reachable.** The timer's value is `Frame - Started`, and `Frame` is
   the game-wide counter `CONQUER.CPP` increments. The normaliser's
   `fix_static_lazy_cells` turns it into a `OnceLock`-held static with
   `_get`/`_get_mut` accessors, so the wrapper reads and writes it the same way
   the game's own loop does.
4. **Nothing to route.** There is no `libc` spelling in this closure and no
   buffer to free — the module is pure state-machine arithmetic over a frame
   count.

Usage: patch_door_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = (
    "Control", "Stages", "State", "IsToRedraw",
    "Stage", "Timer", "Rate",
    "Started", "DelayTime", "WasStarted", "Accumulated",
)


def publish_state(text: str) -> None:
    """Make each struct's own state reachable from the wrapper."""
    for marker in ("pub struct DoorClass {", "pub struct StageClass {",
                   "pub struct CDTimerClass_FrameTimerClass_ {",
                   "pub struct BasicTimerClass_FrameTimerClass_ {"):
        if marker not in text:
            continue
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in PUBLISHED:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    # Not every field exists on every struct — the stage carries only three of
    # these — so the check is that no occurrence of one of these names is left
    # private, rather than that each appears everywhere.
    for name in PUBLISHED:
        private = re.search(r"\n\s*%s:" % re.escape(name), text)
        if private and "pub %s:" % name not in text:
            raise SystemExit("patch_door_output: %s is still private" % name)
    return text


def assert_frame_is_reachable(text: str) -> None:
    """`Frame`, the game-wide frame counter the timer is measured against."""
    for accessor in ("Frame_0_get", "Frame_0_get_mut"):
        if not re.search(r"pub unsafe fn %s\(" % accessor, text):
            raise SystemExit(
                "patch_door_output: `%s` is not available, so the timer's value "
                "cannot be read" % accessor)


def flatten_base_into_derived(text: str) -> str:
    """Hoist `BasicTimerClass<T>`'s fields into `CDTimerClass<T>`'s layout.

    The shipped class derives from the basic timer, so its object begins with the
    base's two fields and its own two follow. cpp2rust emits the derived struct
    with only its own fields, but the method bodies it *did* translate reach
    `(*this).Started` -- a base member -- so the layout must carry them or the
    translation does not compile at all. This is the same flattening the tool
    does for a member; here it has to be done for a base.

    The order matters: `Timer` then `Started` then the derived's own two, which
    is exactly `CDTimerClass<T>`'s layout.
    """
    marker = "pub struct CDTimerClass_FrameTimerClass_ {"
    if marker not in text:
        raise SystemExit("patch_door_output: the countdown timer struct is missing")
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    if "pub Started" in body:
        return text          # already flattened: the pre-pass is idempotent

    # The base's two fields go first, at offset zero, and the derived's own two
    # follow.
    head, _, rest = body.partition("{")
    own = [l for l in rest.strip("\n").split("\n")
           if "DelayTime" in l or "WasStarted" in l]
    if len(own) != 2:
        raise SystemExit(
            "patch_door_output: the countdown timer carries %d of its own fields"
            % len(own))
    body = (head + "{\n    pub Timer: FrameTimerClass,\n    pub Started: u64,\n"
            + "\n".join(l.rstrip(",") + "," for l in own))
    text = text[:i] + body + text[j:]

    # The bodies the tool *did* translate reach the base's member through a
    # `cast_const()`, which is a no-op on an already-const pointer and cannot
    # change the type. Reaching a base member through the derived is a real
    # cast, and the tool spells base conversions that way everywhere else, so
    # these call sites are rewritten to match.
    text = text.replace(
        "BasicTimerClass_FrameTimerClass_::Value((this).cast_const())",
        "BasicTimerClass_FrameTimerClass_::Value((this).cast())")
    if "Started" not in text[text.index(marker):text.index("\n}\n", text.index(marker))]:
        raise SystemExit("patch_door_output: the base's fields did not survive")
    return text


# ---------------------------------------------------------------------------
# The countdown timer's own bodies.
#
# `BasicTimerClass<T>` and `CDTimerClass<T>` both have constructors that
# initialise a *base* class, and cpp2rust skips exactly those: it emitted the
# two bodies whose initialiser lists touch only members (`BasicTimerClass<T>
# ::Value`, `CDTimerClass<T>::operator unsigned long`) and dropped the six that
# name a base — constructors, `Stop`, `Start`, `Is_Active` — leaving every call
# site dangling. They are transcribed here from the shipped header, which is
# where they live: `FTIMER.H`, inline, inside the templates.
# ---------------------------------------------------------------------------
TIMER_BODIES = '''
impl BasicTimerClass_FrameTimerClass_ {
    /// `BasicTimerClass<T>(unsigned long set)` — the shipped spelling.
    ///
    /// Starts counting from `Frame - set`, which is what makes a timer whose
    /// value was captured earlier still read correctly.
    pub unsafe fn construct_1(this: *mut Self, mut set: u64) {
        (&raw mut (*this).Timer).write(Default::default());
        (&raw mut (*this).Started).write(
            ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u64)
                .wrapping_sub(set));
    }

    /// `BasicTimerClass<T>(NoInitClass const &)` — the shipped spelling.
    ///
    /// Leaves the object uninitialised, which is how an array of timers is
    /// built without paying for the clock read on every element.
    pub unsafe fn construct_2(this: *mut Self, _x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(Default::default());
    }

    /// `~BasicTimerClass<T>()` — does nothing.
    pub unsafe fn destruct(this: *mut Self) {}
}

impl CDTimerClass_FrameTimerClass_ {
    /// `CDTimerClass<T>(unsigned long set)` — the shipped spelling.
    ///
    /// The base is constructed with 0 (so it counts from now), the remaining
    /// ticks are `set`, and the timer has not been started.
    pub unsafe fn construct_1(this: *mut Self, mut set: u64) {
        BasicTimerClass_FrameTimerClass_::construct_1(this.cast(), 0_u64);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }

    /// `CDTimerClass<T>(NoInitClass const &)` — the shipped spelling.
    ///
    /// The base is left uninitialised, and the timer has not been started.
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        BasicTimerClass_FrameTimerClass_::construct_2(this.cast(), x);
        (&raw mut (*this).DelayTime).write(0_u64);
        (&raw mut (*this).WasStarted).write(false);
    }

    /// `~CDTimerClass<T>()` — does nothing.
    pub unsafe fn destruct(this: *mut Self) {}

    /// `CDTimerClass<T>::operator () ()` — the remaining ticks.
    ///
    /// A running timer has counted `Frame - Started` ticks since it was set,
    /// and what is left is the difference; once it has run past the end the
    /// answer is zero, and a stopped timer still holds exactly what `Stop()`
    /// stored in it.
    pub unsafe fn operator_call(this: *const Self) -> u64 {
        let mut remain: u64 = (*this).DelayTime;
        if (((unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast()) }))
            != (0))
        {
            let mut value: u64 = unsafe {
                BasicTimerClass_FrameTimerClass_::Value((this).cast())
            };
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return (0);
            }
        }
        return (remain);
    }

    /// `CDTimerClass<T>::Stop()` — pause the countdown.
    ///
    /// The ticks that are left are folded into `DelayTime` and the base is
    /// marked stopped, so a subsequent read answers with what is left rather
    /// than counting the pause.
    pub unsafe fn Stop(this: *mut Self) {
        if (((unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast()) })) != (0)) {
            (*this).DelayTime = unsafe { CDTimerClass_FrameTimerClass_::operator_call((this).cast_const()) };
            unsafe { (&raw mut (*(this as *mut BasicTimerClass_FrameTimerClass_)).Started).write(4294967295_u64) };
        }
    }

    /// `CDTimerClass<T>::Start()` — resume a paused countdown.
    ///
    /// Remembering that the timer *was* started is what separates a timer that
    /// has never run from one that was stopped.
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        let started = unsafe { (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started };
        if (started == (4294967295_u64)) {
            unsafe {
                (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started =
                    ((unsafe { FrameTimerClass::operator_call(&raw const (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Timer) }) as u64);
            }
        }
    }

    /// `CDTimerClass<T>::Is_Active()` — is the countdown running?
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (unsafe { (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started } != (4294967295_u64));
    }
}
'''


def add_missing_timer_bodies(text: str) -> None:
    """Add the countdown-timer bodies cpp2rust dropped.

    Every one of them has a base-class initialiser, which is the shape the
    translator skips — and every call site the module makes through them would
    otherwise dangle.
    """
    for name in ("construct_1", "construct_2", "operator_call", "Stop", "Start",
                 "Is_Active"):
        if re.search(r"CDTimerClass_FrameTimerClass_%s\(" % name, text.split(
                "impl DoorClass")[0]):
            raise SystemExit(
                "patch_door_output: the countdown timer already carries %s" % name)
    # The bodies go between the countdown timer's block and the stage's, so the
    # file still reads base, derived, member.
    anchor = "#[repr(C)]\n#[derive(Clone)]\npub struct StageClass {"
    if anchor not in text:
        raise SystemExit("patch_door_output: the stage struct is missing")
    text = text.replace(anchor, TIMER_BODIES.strip() + "\n\n" + anchor, 1)
    return text


DOOR_DEFAULT_CTOR = '''impl DoorClass {
    /// `DoorClass::DoorClass(void)` -- the shipped spelling, transcribed.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, and the
    /// normaliser drops that trait's impls, so the constructor the module is
    /// *actually* constructed with was missing. It is restored here from the
    /// shipped source, and it is not a formality: `DoorClass(NoInitClass
    /// const &)` leaves `State`, `Stages` and `IsToRedraw` **uninitialised**
    /// (its member-init list names only `Control`), and a door whose state is
    /// uninitialised neither opens nor answers a stage. `Door::new()` calls
    /// this constructor, not the no-init one.
    pub unsafe fn construct_0(this: *mut Self) {
        // `StageClass(void) : Stage(0), Timer(0), Rate(0) {}` -- the shipped
        // spelling, transcribed: the stage driver starts at zero, with a fresh
        // rate-zero countdown timer.
        let __c = &mut *(&raw mut (*this).Control);
        let mut __t: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut __t, 0_u64);
        __c.Stage = 0_u32;
        __c.Timer = __t;
        __c.Rate = 0_i32;
        (*this).State = anon_1_IS_CLOSED;
        (*this).IsToRedraw = (false as u32);
        (*this).Stages = 0_u8;
    }
}
'''


def add_default_constructor(text: str) -> None:
    """Restore `DoorClass::DoorClass(void)`, which the normaliser dropped."""
    if "pub unsafe fn construct_0(this: *mut Self)" in text:
        return text
    anchor = "#[repr(C)]\n#[derive(Clone)]\npub struct DoorClass {"
    if anchor not in text:
        raise SystemExit("patch_door_output: the door struct is missing")
    text = text.replace(anchor, DOOR_DEFAULT_CTOR.strip() + "\n\n" + anchor, 1)
    if text.count("pub unsafe fn construct_0(this: *mut Self)") != 1:
        raise SystemExit("patch_door_output: the default ctor was not added once")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct DoorClass {" not in text:
        raise SystemExit("patch_door_output: the DoorClass struct is missing")
    if "pub struct StageClass {" not in text:
        raise SystemExit("patch_door_output: the StageClass struct is missing")
    for method in ("AI", "Open_Door", "Close_Door", "Door_Stage"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_door_output: the method `%s` is missing" % method)
    for method in ("Graphic_Logic", "Fetch_Stage", "Set_Stage", "Set_Rate",
                   "About_To_Change"):
        if not re.search(r"fn %s\(" % method, text):
            raise SystemExit(
                "patch_door_output: the stage method `%s` is missing" % method)

    assert_frame_is_reachable(text)
    text = publish_state(text)
    text = flatten_base_into_derived(text)
    text = add_missing_timer_bodies(text)
    text = add_default_constructor(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_door_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_door_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_door_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())