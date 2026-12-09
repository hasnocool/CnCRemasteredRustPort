#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``rand`` translation needs.

``REDALERT/RAND.CPP`` is a 256-entry deterministic table walk (``Sim_Random``)
plus a fixed-point range pick (``Sim_IRandom``) whose only closure member is
``Fixed_To_Cardinal``. ``tools/prepare_rand.py`` gets it as far as compiling C++
by routing the umbrella at ``randstub.h``, which spells that one function as the
integer expression its six MASM instructions are.

What the translation still needs is small but *not* cosmetic:

1. **The byte increment.** The shipped ``((unsigned char&)SimRandIndex)++``
   increments the **low byte** of the 32-bit index -- little-endian x86
   behaviour, not a portable expression. cpp2rust lowers it to
   ``postfix_inc()`` on the whole ``i32``, which steps ``255 -> 256`` and reads
   the 257th entry of a 256-entry table. The original wraps ``255 -> 0``, so the
   generated increment is re-spelled as ``(index + 1) & 0xFF``. This is the one
   repair, and it is the subtle thing the harness pins: after a reset the first
   draw is ``206`` (table[1]), and the 256th draw is ``71`` (table[0]), not a
   panic.

2. **The table is the shipped one.** The post-pass asserts the literal is all
   **256** values of the shipped permutation, with three positions pinned to
   the bytes read off ``RAND.CPP``. A wrong table still compiles and still
   "looks random", so the pin is the check.

3. **The fixed-point clamp.** The post-pass asserts the generated body still
   carries the low-half multiply, the ``+ 0x80``, the ``0xFF000000`` test, the
   ``0xFFFF`` answer and the ``>> 8`` -- the shape of the six-instruction
   sequence -- because a first reading of ``mul edx`` gets the truncation wrong.

Usage: patch_rand_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped table's first, second and last entries, read off `RAND.CPP`.
TABLE_PINS = {0: 71, 1: 206, 255: 106}


def find_fn(text: str, name: str) -> tuple:
    """Return (start, body) for `name_<digits>(...)`, body between braces."""
    m = re.search(r"pub unsafe fn %s_\d+\(" % re.escape(name), text)
    if not m:
        raise SystemExit("patch_rand_output: the function `%s` is missing" % name)
    brace = text.index("{", m.end())
    depth = 0
    i = brace
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                break
        i += 1
    return m.start(), text[brace + 1:i]


def assert_fixed_to_cardinal(text: str) -> None:
    _, body = find_fn(text, "Fixed_To_Cardinal")
    for want, why in (
            ("wrapping_mul", "the low-half 32-bit product (`mul edx`)"),
            ("128", "the `add eax,080h` rounding"),
            ("4278190080", "the `test eax,0FF000000h` mask"),
            ("65535", "the `0xFFFF` overflow answer"),
            (">> (8)", "the closing `shr eax,8`")):
        if want not in body:
            raise SystemExit(
                "patch_rand_output: Fixed_To_Cardinal lost %s" % why)


def assert_table(text: str) -> None:
    """The literal is the shipped 256-byte permutation, positions pinned."""
    m = re.search(r"unsafe fn __static_init_(_randvals_\d+)\(\)", text)
    if not m:
        raise SystemExit("patch_rand_output: the `_randvals` static is missing")
    start = text.index("{", m.end())
    depth = 0
    i = start
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                break
        i += 1
    values = [int(v) for v in re.findall(r"\b(\d+)_u8\b", text[start:i])]
    if len(values) != 256:
        raise SystemExit(
            "patch_rand_output: the table has %d entries, expected 256"
            % len(values))
    if sorted(values) != list(range(256)):
        raise SystemExit(
            "patch_rand_output: the table is not a permutation of 0..255")
    for index, want in TABLE_PINS.items():
        if values[index] != want:
            raise SystemExit(
                "patch_rand_output: table[%d] is %d, the shipped byte is %d"
                % (index, values[index], want))


def fix_byte_increment(text: str) -> str:
    """Re-spell the whole-`i32` increment as the shipped low-byte wrap."""
    # Already repaired? The patch is idempotent.
    if re.search(r"\*\w*SimRandIndex\w*_get_mut\(\) = "
                 r"\(\*\w*SimRandIndex\w*_get_mut\(\) \+ 1\) & 0xFF;", text):
        return text
    pattern = re.compile(r"\(\*(\w+_get_mut\(\))\)\.postfix_inc\(\);")
    matches = list(pattern.finditer(text))
    if len(matches) != 1:
        raise SystemExit(
            "patch_rand_output: expected one postfix_inc index step, found %d"
            % len(matches))
    m = matches[0]
    accessor = "*" + m.group(1)
    if "SimRandIndex" not in accessor:
        raise SystemExit(
            "patch_rand_output: the postfix_inc is not on SimRandIndex: %s"
            % accessor)
    replacement = "%s = (%s + 1) & 0xFF;" % (accessor, accessor)
    text = text[:m.start()] + replacement + text[m.end():]
    return text


def assert_sim_irandom(text: str) -> None:
    _, body = find_fn(text, "Sim_IRandom")
    for want, why in (
            ("Fixed_To_Cardinal", "the Fixed_To_Cardinal call"),
            ("Sim_Random", "the Sim_Random call"),
            ("minval", "the shipped minval subtraction/addition")):
        if want not in body:
            raise SystemExit(
                "patch_rand_output: Sim_IRandom lost %s" % why)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Every function the translation is expected to carry.
    for fn in ("Fixed_To_Cardinal", "Sim_Random", "Sim_IRandom"):
        find_fn(text, fn)

    assert_fixed_to_cardinal(text)
    assert_table(text)
    assert_sim_irandom(text)
    text = fix_byte_increment(text)

    # The repaired increment must be present exactly once.
    if text.count("& 0xFF;") < 1:
        raise SystemExit("patch_rand_output: the byte increment was not applied")
    if "postfix_inc" in text:
        raise SystemExit(
            "patch_rand_output: a whole-word `postfix_inc` survived")

    # Nothing host-dependent or routed at a shim may survive: this closure is
    # four free functions and a table.
    for bad in ("libc::", "std::cell::LazyCell::", "libcc2rs::"):
        if bad in text:
            raise SystemExit("patch_rand_output: %s survived" % bad)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_rand_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_rand_output: fixed-point clamp pinned, table is the shipped "
          "permutation, byte-wrap increment applied -> %s" % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
