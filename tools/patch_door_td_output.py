#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `DoorClass` translation needs.

`TIBERIANDAWN/DOOR.CPP` is a door's state machine -- closed, opening, open,
closing -- driven by a `StageClass` that counts frames. `tools/prepare_door_td.py`
gets it as far as compiling C++ by routing the umbrella at `doorstub.h`, which
supplies the one name the unit reaches: `STAGE.H`'s `StageClass`.

What the translation still needs is small, and this pass asserts the twin's
constants **before** it rewrites anything, because they are where a copy of the
Red Alert crate goes wrong:

1. **The stage clock is bytes, not `CDTimerClass`.** Tiberian Dawn's `STAGE.H`
   carries `unsigned short Stage`, `unsigned char StageTimer` and `unsigned char
   Rate`; `Graphic_Logic()` decrements `StageTimer` once per frame. The Red
   Alert crate's `CDTimerClass<FrameTimerClass>`, its `Frame` global and its
   `Started`/`DelayTime` fields have no analogue. A translation that carried
   them would compile and answer a different animation on every frame the
   clock advanced.
2. **The widths are shipped constants.** `Stage` is 16 bits, `StageTimer`,
   `Rate` and `Stages` are 8 bits, and the state enum is 0..3 in this order.
   `patch_door_td_output.py` asserts each one and exits non-zero naming the
   one that disagrees.
3. **Every field published.** cpp2rust leaves them private; the wrapper reads
   the door's state, the stage count, the byte timer and the redraw flag.
4. **The shipped default constructors restored.** The normaliser drops the
   `DefaultConstructibleUnsafe` bodies, so the two constructors the module is
   actually built with (`StageClass(void)` and `DoorClass(void)`) are spelled
   here from the shipped headers.
5. **Nothing to route.** There is no `libc` spelling and no buffer to free: the
   module is pure state-machine arithmetic over two bytes and a stage count.

Usage: patch_door_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("Control", "Stages", "State", "IsToRedraw",
             "Stage", "StageTimer", "Rate")

# The shipped TD constants, read off `TIBERIANDAWN/DOOR.H:45-56` and
# `TIBERIANDAWN/STAGE.H:44-57`, not off the Red Alert crate. A wrong value must
# be named, not silently rewritten.
STATE_VALUES = (
    ("anon_0_IS_CLOSED", 0),
    ("anon_0_IS_OPENING", 1),
    ("anon_0_IS_OPEN", 2),
    ("anon_0_IS_CLOSING", 3),
)

FIELD_WIDTHS = (
    ("StageClass", "Stage", "u16", "unsigned short"),
    ("StageClass", "StageTimer", "u8", "unsigned char"),
    ("StageClass", "Rate", "u8", "unsigned char"),
    ("DoorClass", "Stages", "u8", "unsigned char"),
    ("DoorClass", "State", "anon_0", "the anonymous state enum"),
)

# The RA crate's timer machinery. The TD closure must not carry any of it.
RA_TIMER_SPELLINGS = ("CDTimerClass", "FrameTimerClass", "TTimerClass",
                      "BasicTimerClass", "DelayTime", "WasStarted")


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_door_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    """Every shipped TD constant, before any rewrite."""
    for name, value in STATE_VALUES:
        pattern = r"pub const %s: anon_0 = %d;" % (re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(r"pub const %s: anon_0 = ([^;]+);" % re.escape(name), text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_door_td_output: %s is %s, the shipped Tiberian Dawn "
                "value is %d" % (name, seen, value))

    for struct, field, rust_width, shipped in FIELD_WIDTHS:
        body = struct_body(text, struct)
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), rust_width)
        if not re.search(pattern, body):
            found = re.search(r"\n\s*(?:pub\s+)?%s:\s*([^,]+)," % re.escape(field), body)
            seen = found.group(1).strip() if found else "absent"
            raise SystemExit(
                "patch_door_td_output: %s::%s is %s, the shipped Tiberian Dawn "
                "width is %s (%s)" % (struct, field, seen, rust_width, shipped))

    # `Set_Rate` takes the shipped `unsigned char`, which is the whole of the
    # TD rate-truncation behaviour; an RA-shaped `int` would be a different door.
    if not re.search(r"pub unsafe fn Set_Rate\(this: \*mut Self, mut rate: u8\)", text):
        raise SystemExit(
            "patch_door_td_output: StageClass::Set_Rate does not take the "
            "shipped unsigned char rate")


def impl_blocks(text: str, name: str) -> str:
    """Concatenate every `impl <name> { ... }` body (default impls excluded)."""
    bodies = []
    for match in re.finditer(r"impl %s \{" % re.escape(name), text):
        i = match.end() - 1
        depth = 0
        for k in range(i, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    bodies.append(text[i:k])
                    break
    return "\n".join(bodies)


def assert_shape(text: str) -> None:
    """Every member and its overload count, before any rewrite."""
    door = impl_blocks(text, "DoorClass")
    stage = impl_blocks(text, "StageClass")
    for method in ("AI", "Open_Door", "Close_Door", "Door_Stage"):
        count = len(re.findall(r"pub unsafe fn %s\(" % method, door))
        if count != 1:
            raise SystemExit(
                "patch_door_td_output: DoorClass::%s appears %d times, the "
                "shipped source has one definition" % (method, count))
    for method in ("AI", "Graphic_Logic", "Fetch_Stage", "Fetch_Rate",
                   "Set_Stage", "Set_Rate"):
        count = len(re.findall(r"pub unsafe fn %s\(" % method, stage))
        if count != 1:
            raise SystemExit(
                "patch_door_td_output: StageClass::%s appears %d times, the "
                "shipped source has one definition" % (method, count))
    for spelling in RA_TIMER_SPELLINGS:
        if re.search(r"\b%s\b" % spelling, text):
            raise SystemExit(
                "patch_door_td_output: the Red Alert spelling %s survived into "
                "the TD translation" % spelling)
    if "pub struct DoorClass {" not in text or "pub struct StageClass {" not in text:
        raise SystemExit("patch_door_td_output: a shipped struct is missing")


def publish_state(text: str) -> str:
    """Make each struct's own state reachable from the wrapper."""
    for name in ("DoorClass", "StageClass"):
        marker = "pub struct %s {" % name
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for field in PUBLISHED:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(field),
                          lambda m: "\n%spub %s:" % (m.group(1), field), body)
        text = text[:i] + body + text[j:]
    for field in PUBLISHED:
        private = re.search(r"\n\s*%s:" % re.escape(field), text)
        if private and "pub %s:" % field not in text:
            raise SystemExit("patch_door_td_output: %s is still private" % field)
    return text


STAGE_CTOR = '''impl StageClass {
    /// `StageClass(void)` -- the shipped Tiberian Dawn spelling, transcribed.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, and the
    /// normaliser drops that trait's impls. The three bytes are the whole
    /// constructor, and they are the clock's initial state: a stopped stage
    /// driver with a zero rate.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).StageTimer = 0_u8;
        (*this).Stage = 0_u16;
        (*this).Rate = 0_u8;
    }
}

'''

DOOR_CTOR = '''impl DoorClass {
    /// `DoorClass::DoorClass(void)` -- the shipped spelling, transcribed.
    ///
    /// The stage driver is default-constructed first (it is a member, not a
    /// base), then the door is set closed with no stages and no redraw request.
    pub unsafe fn construct_0(this: *mut Self) {
        StageClass::construct_0(&raw mut (*this).Control);
        (*this).State = anon_0_IS_CLOSED;
        (*this).IsToRedraw = (false as u32);
        (*this).Stages = 0_u8;
    }
}

'''


def add_default_constructors(text: str) -> str:
    """Restore the two shipped default constructors the normaliser dropped."""
    if "pub unsafe fn construct_0(this: *mut Self)" not in text:
        anchor = "impl Default for StageClass {"
        if anchor not in text:
            raise SystemExit("patch_door_td_output: the stage default impl is missing")
        text = text.replace(anchor, STAGE_CTOR + anchor, 1)
        anchor = "impl Default for DoorClass {"
        if anchor not in text:
            raise SystemExit("patch_door_td_output: the door default impl is missing")
        text = text.replace(anchor, DOOR_CTOR + anchor, 1)
    if text.count("pub unsafe fn construct_0(this: *mut Self)") != 2:
        raise SystemExit(
            "patch_door_td_output: expected two shipped default constructors, "
            "found %d" % text.count("pub unsafe fn construct_0(this: *mut Self)"))
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    assert_constants(text)

    text = publish_state(text)
    text = add_default_constructors(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_door_td_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_door_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_door_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
