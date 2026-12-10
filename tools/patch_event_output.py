#!/usr/bin/env python3
"""Semantic fixes the EventClass translation needs. Usage: IN.rs OUT.rs

cpp2rust expands every shipped bit field into a full word, which changes
sizes, layouts and truncation semantics. The fixes restore the shipped
shapes (every replacement asserted):

1. **`TARGET_COMPOSITE.Sub`** becomes one packed `Word` (Mantissa low 24
   bits, Exponent high 8 -- the shipped little-endian layout), with the
   six field writes and two reads rewritten as masked word updates.
2. **`TargetClass`** (an empty struct in the generated code, its base
   dropped) becomes a type alias for `xTargetClass`; its constructor impl
   merges into `xTargetClass`'s and its duplicate `Default` impl goes.
   The shipped slicing assignments (`Whom = target`) then type-check.
3. **`SpecialClass`** collapses its thirteen expanded bit fields back to
   the single shipped bit-field word plus the 128-byte padding, so
   `sizeof` is the shipped 132 again (the `EventLength[SPECIAL]` entry).
4. **Bit-field truncation**: `ID` assignments mask to 5 bits and `Frame`
   assignments to 26 bits, as the shipped bit fields do.
5. **Globals**: the `PlayerPtr_2`/`Frame_1` LazyCells (whose definitions
   normalisation dropped) reroute to the crate's `event_player_id()` /
   `event_frame()` accessors.
"""
import re
import sys
from pathlib import Path

SPECIAL_FIELDS = (
    "IsShadowGrow", "IsSpeedBuild", "IsFromInstall", "IsCaptureTheFlag",
    "IsInert", "IsThreePoint", "IsTGrowth", "IsTSpread", "IsFromWChat",
    "UseMCVDeploy", "IsMCVDeploy", "IsEarlyWin", "ModernBalance",
)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. Packed TARGET_COMPOSITE sub-struct.
    old_sub = """pub struct anon_0 {
    pub Mantissa: u32,
    pub Exponent: u32,
}"""
    new_sub = """pub struct anon_0 {
    pub Word: u32,
}"""
    if text.count(old_sub) != 1:
        raise SystemExit("patch_event: anon_0 shape not found once")
    text = text.replace(old_sub, new_sub, 1)

    text, n = re.subn(
        r"\(\*this\)\.Target\.Sub\.Mantissa = \(([^;]*)\);",
        r"(*this).Target.Sub.Word = ((*this).Target.Sub.Word & 0xFF00_0000) | (((\1) as u32) & 0x00FF_FFFF);",
        text)
    if n != 3:
        raise SystemExit(f"patch_event: Mantissa writes found {n}, want 3")
    text, n = re.subn(
        r"\(\*this\)\.Target\.Sub\.Exponent = \(([^;]*)\);",
        r"(*this).Target.Sub.Word = ((*this).Target.Sub.Word & 0x00FF_FFFF) | (((( \1) as u32) & 0xFF) << 24);",
        text)
    if n != 3:
        raise SystemExit(f"patch_event: Exponent writes found {n}, want 3")
    old_val = "return ((*this).Target.Sub.Mantissa);"
    if text.count(old_val) != 1:
        raise SystemExit("patch_event: Value() read not found once")
    text = text.replace(old_val,
                        "return ((*this).Target.Sub.Word & 0x00FF_FFFF);", 1)
    old_val = "((*this).Target.Sub.Exponent as i32)"
    if text.count(old_val) != 1:
        raise SystemExit("patch_event: Is_Valid() read not found once")
    text = text.replace(old_val,
                        "(((*this).Target.Sub.Word >> 24) as i32)", 1)

    # 2. TargetClass as alias for xTargetClass.
    old_tc = """#[repr(C)]
#[derive(Copy, Clone)]
pub struct TargetClass {}"""
    if text.count(old_tc) != 1:
        raise SystemExit("patch_event: TargetClass struct not found once")
    text = text.replace(old_tc, "pub type TargetClass = xTargetClass;", 1)
    old_impl = "\nimpl TargetClass {\n    pub unsafe fn construct_1("
    if text.count(old_impl) != 1:
        raise SystemExit("patch_event: TargetClass impl not found once")
    text = text.replace(old_impl,
                        "\nimpl xTargetClass {\n    pub unsafe fn construct_1(", 1)
    tc_default = re.compile(
        r"impl Default for TargetClass \{.*?\n\}\n", re.S)
    text, n = tc_default.subn("", text, count=1)
    if n != 1:
        raise SystemExit("patch_event: TargetClass Default impl not removed")

    # 3. Packed SpecialClass: first field becomes the word, rest are deleted.
    for _round in range(2):
        for pos, field in enumerate(SPECIAL_FIELDS):
            pat = re.compile(r"(?m)^(\s*(?:pub )?)(" + field + r"): (u32|0_u32),$")

            def _collapse(m, pos=pos):
                if pos == 0:
                    return f"{m.group(1)}Bits: {m.group(3)},"
                return ""

            text, n = pat.subn(_collapse, text, count=1)
            if n != 1:
                raise SystemExit(
                    f"patch_event: SpecialClass field {field} round {_round}")

    # 4+5. Globals reroute with bit-field masks.
    old_id = "(*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;"
    if text.count(old_id) != 13:
        raise SystemExit(f"patch_event: ID assigns found {text.count(old_id)}, want 13")
    text = text.replace(old_id, "(*this).ID = crate::event_player_id() & 31;")
    old_fr = "(*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);"
    if text.count(old_fr) != 13:
        raise SystemExit(f"patch_event: Frame assigns found {text.count(old_fr)}, want 13")
    text = text.replace(old_fr,
                        "(*this).Frame = (crate::event_frame() as u32) & 0x03FF_FFFF;")

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
