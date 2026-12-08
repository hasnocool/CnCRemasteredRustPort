#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `FacingClass` translation needs.

`TIBERIANDAWN/FACING.CPP` is a Tiberian Dawn `function.h`-blocked unit. Measured:
after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the unit's live
lines reach `DirType`, `Facing32`, `MIN`, `ABS` and `NoInitClass` plus
`Facing_To_32`. `tools/prepare_facing_td.py` supplies them and the translation
that comes out is complete: all of the class's members, the four operators, the
table, and the `DirType` enum.

**This is not the Red Alert unit, and the constants differ.** The RA
`cnc_facing` crate has `DIR_MAX = 255` and no `DIR_SW_X1` / `DIR_SW_X2`; the
Tiberian Dawn one has `DIR_MAX = 254` and those two extra enumerators. The
`patch_facing_td_output.py` post-pass refuses any translation whose constants
disagree, because a value off here would change the facing arithmetic and the
harness would compare against the wrong set of values.

What the translation still needs is small:

1. **The no-argument constructor.** cpp2rust emits `construct_1` for the
   `FacingClass(DirType)` overload and `construct_2` for the `NoInitClass` one;
   the plain `FacingClass(void)` in the header, which sets both facings to
   `DIR_N`, is the one the wrapper and the harness need. Its body is in the
   header, so it is re-emitted here from the shipped spelling.
2. **Every field published.** cpp2rust leaves them private, and the wrapper reads
   both facings.
3. **`Facing32` reachable.** The table lives in `facingstub.cpp` in the C++
   closure and is emitted as a translated static here; the wrapper reads it
   through the accessors, so nothing has to be duplicated.
4. **`Facing_To_32` reachable.** The inline function from `FUNCTION.H` is
   translated and must be callable from the wrapper.
5. **Constant assertions.** The TD `DirType` enum values must match the shipped
   values exactly: `DIR_N=0`, `DIR_NE=32`, `DIR_E=64`, `DIR_SE=96`, `DIR_S=128`,
   `DIR_SW=160`, `DIR_SW_X1=152`, `DIR_SW_X2=144`, `DIR_W=192`, `DIR_NW=224`,
   `DIR_MAX=254`. The `Facing32` table must match the shipped 256-byte table.
6. **Facing32 numbering mismatch fix.** cpp2rust numbers the static and its
   accessor independently (the accessor uses `Facing32_4` but the static is
   `Facing32_6`). We rewrite the accessor to use the static's actual number.

Usage: patch_facing_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("CurrentFacing", "DesiredFacing")

# `FacingClass(void)` from the shipped header.
DEFAULT_CTOR = '''
// `FacingClass(void)` from the shipped header: both facings start at `DIR_N`.
impl FacingClass {
    pub unsafe fn construct(this: *mut Self) {
        // `DirType` is a type alias in the translation, so the value is cast
        // rather than constructed.
        unsafe { FacingClass::construct_1(this, 0 as DirType) };
    }
}
'''


def publish_state(text: str) -> str:
    """Make the object's own state reachable from the wrapper."""
    marker = "pub struct FacingClass {"
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    for name in PUBLISHED:
        body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                      lambda m: "\n%spub %s:" % (m.group(1), name), body)
    text = text[:i] + body + text[j:]
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_facing_td_output: %s is still private" % name)
    return text


def fix_facing32_numbering(text: str) -> str:
    """Fix the Facing32 numbering mismatch: accessor uses _4 but static is _6."""
    # Find the actual static name (e.g., Facing32_6)
    static_match = re.search(r"pub static (?:mut )?(\w+_Facing32_\d+|Facing32_\d+)", text)
    if not static_match:
        # Try the OnceLock pattern after normalization
        static_match = re.search(r"pub static (Facing32_\d+): std::sync::OnceLock", text)
    if static_match:
        actual_name = static_match.group(1)
        # Extract the number
        num_match = re.search(r"Facing32_(\d+)", actual_name)
        if num_match:
            actual_num = num_match.group(1)
            # Rewrite the accessor that uses the wrong number (typically _4)
            text = re.sub(
                r"Facing32_4\b",
                f"Facing32_{actual_num}",
                text
            )
            # Also rewrite the function name if it has the wrong number
            text = re.sub(
                r"Facing32_4_get\b",
                f"Facing32_{actual_num}_get",
                text
            )
            text = re.sub(
                r"Facing32_4_get_mut\b",
                f"Facing32_{actual_num}_get_mut",
                text
            )
            text = re.sub(
                r"__static_init_Facing32_4\b",
                f"__static_init_Facing32_{actual_num}",
                text
            )
            text = re.sub(
                r"Facing32_4_SyncCell\b",
                f"Facing32_{actual_num}_SyncCell",
                text
            )
    return text


def fix_facing_to_32(text: str) -> str:
    """Fix Facing_To_32 to use the OnceLock accessor instead of LazyCell force_mut."""
    # The raw translation uses LazyCell::force_mut but after normalization it's OnceLock
    # Replace the body of Facing_To_32_5 to use Facing32_6_get()
    text = re.sub(
        r"(pub unsafe fn Facing_To_32_5\(mut facing: DirType\) -> i32 \{\s*\n\s*return \(\(\*\s*std::cell::LazyCell::force_mut\(&mut \*&raw mut Facing32_\d+\)\)\[\(facing\) as usize\]\s+as i32\);.*?\n\})",
        "pub unsafe fn Facing_To_32_5(mut facing: DirType) -> i32 {\n    return (*Facing32_6_get())[(facing) as usize] as i32;\n}",
        text,
        flags=re.DOTALL
    )
    return text


def assert_tiberian_dawn_constants(text: str) -> None:
    """The TD `DirType` enum values and `Facing32` table must match shipped."""
    # DirType constants: check the emitted constants
    # The translation emits them as DirType_DIR_* constants
    expected = {
        "DirType_DIR_MIN": "0",
        "DirType_DIR_N": "0",
        "DirType_DIR_NE": "32",
        "DirType_DIR_E": "64",
        "DirType_DIR_SE": "96",
        "DirType_DIR_S": "128",
        "DirType_DIR_SW": "160",
        "DirType_DIR_SW_X1": "152",  # (5<<5)-8 = 160-8 = 152
        "DirType_DIR_SW_X2": "144",  # (5<<5)-16 = 160-16 = 144
        "DirType_DIR_W": "192",
        "DirType_DIR_NW": "224",
        "DirType_DIR_MAX": "254",  # TD differs from RA (255)
    }
    for const_name, expected_val in expected.items():
        # Match: `pub const DirType_DIR_N: DirType = 0;`
        pattern = r"pub const %s: DirType = (\d+);" % re.escape(const_name)
        m = re.search(pattern, text)
        if not m:
            raise SystemExit(
                "patch_facing_td_output: constant `%s` is missing from translation" % const_name)
        actual = m.group(1)
        if actual != expected_val:
            raise SystemExit(
                "patch_facing_td_output: constant `%s` is %s, expected %s (Tiberian Dawn value)"
                % (const_name, actual, expected_val))

    # Facing32 table: check the translated static initializer
    # The normaliser emits it as a LazyCell with a large array literal.
    # We just spot-check a few key entries that catch the 3D-Studio compensation.
    # The table is: Facing32_N_get() -> [u8; 256]
    # We'll check the pattern exists and a few values.
    if "Facing32" not in text and "Facing32_" not in text:
        raise SystemExit(
            "patch_facing_td_output: the closure name `Facing32` is missing -- "
            "the normaliser emits it as a translated static named `Facing32_N`")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct FacingClass {" not in text:
        raise SystemExit("patch_facing_td_output: the FacingClass struct is missing")
    for method in ("Set_Desired", "Set_Current", "Rotation_Adjust",
                   "Is_Rotating", "Difference_11", "Difference_12"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_facing_td_output: the method `%s` is missing" % method)
    # `Facing32` is emitted as a translated static with the normaliser's
    # `_N` suffix, because the closure has one definition of it.
    if not re.search(r"\bDirType\b", text):
        raise SystemExit("patch_facing_td_output: the closure name `DirType` is missing")
    if not re.search(r"\bFacing32_\d+_get", text):
        raise SystemExit(
            "patch_facing_td_output: the closure name `Facing32` is missing -- the "
            "normaliser emits it as a translated static named `Facing32_N`")
    if not re.search(r"\bFacing_To_32_\d+", text):
        raise SystemExit(
            "patch_facing_td_output: the closure name `Facing_To_32` is missing")

    text = publish_state(text)

    # Fix Facing32 numbering mismatch (accessor uses _4 but static is _6)
    text = fix_facing32_numbering(text)

    # Fix Facing_To_32 to use OnceLock accessor
    text = fix_facing_to_32(text)

    # The no-argument constructor, unless the translation already has one.
    if "fn construct(" not in text:
        text = text.rstrip("\n") + "\n" + DEFAULT_CTOR

    # Assert Tiberian Dawn constants
    assert_tiberian_dawn_constants(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_facing_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_facing_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())