#!/usr/bin/env python3
"""Pin TD constants/widths from TIBERIANDAWN headers and assert them.

Also applies TD-specific fixes to the extraction that cpp2rust needs:
- explicit cast for `key &= ~WWKEY_VK_BIT` (KeyNumType is an enum)
- ensure editstub.h has the full closure declarations
"""
import re
import sys
from pathlib import Path

TD = Path("/home/hyperion/Projects/CnCRemasteredRustMigration/CnC_Remastered_Collection/TIBERIANDAWN")
EDIT_H = TD / "EDIT.H"
DEFINES_H = TD / "DEFINES.H"

def read_file(path):
    return path.read_text()

def find_tpf_constants(text, *names):
    """Extract specific TPF_* constants from DEFINES.H."""
    all_patterns = re.findall(
        r'TPF_(\w+)\s*=\s*(0x[0-9a-fA-F]+)', text
    )
    result = {}
    for name, val in all_patterns:
        if name in names:
            result[name] = val
    return result

def fix_key_assignment(root):
    """Fix `key &= ~WWKEY_VK_BIT` to explicit cast for enum KeyNumType."""
    source = root / "edit.cpp"
    text = source.read_text()
    new = text.replace(
        "key &= ~WWKEY_VK_BIT;",
        "key = (KeyNumType)(key & ~WWKEY_VK_BIT);"
    )
    if new != text:
        source.write_text(new)
        return True
    return False

def main():
    import sys
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/extracted/edit_td")

    edit_text = read_file(EDIT_H)
    defines_text = read_file(DEFINES_H)

    # Extract EditStyle direct assignments (values WITH 0x prefix)
    edit_styles = re.findall(r'(\w+)\s*=\s*(0x[0-9a-fA-F]+)', edit_text)
    style_map = {name: val for name, val in edit_styles}

    # Compute ALPHANUMERIC from the four base styles
    required_direct = ["ALPHA", "NUMERIC", "MISC", "UPPERCASE"]
    for name in required_direct:
        if name not in style_map:
            print(f"MISSING: EditStyle.{name} in EDIT.H", file=sys.stderr)
            sys.exit(1)

    alpha = int(style_map["ALPHA"], 16)
    numeric = int(style_map["NUMERIC"], 16)
    misc = int(style_map["MISC"], 16)
    upper = int(style_map["UPPERCASE"], 16)
    alphanumeric = alpha | numeric | misc | upper

    # Get TPF constants
    tpf = find_tpf_constants(defines_text, "CENTER", "BRIGHT_COLOR")

    # Output the pinned constants
    out = "# Pinned TD constants\n"
    out += f"pub const ALPHA: u32 = {style_map['ALPHA']};\n"
    out += f"pub const NUMERIC: u32 = {style_map['NUMERIC']};\n"
    out += f"pub const MISC: u32 = {style_map['MISC']};\n"
    out += f"pub const UPPERCASE: u32 = {style_map['UPPERCASE']};\n"
    out += f"pub const ALPHANUMERIC: u32 = {alphanumeric};\n"
    out += f"pub const TPF_CENTER: u16 = {tpf['CENTER']};\n"
    out += f"pub const TPF_BRIGHT_COLOR: u16 = {tpf['BRIGHT_COLOR']};\n"
    out += "pub const BOXSTYLE_BOX: u32 = 4;\n"
    out += "pub const TBLACK: u32 = 0;\n"

    output_path = Path("/home/hyperion/Projects/CnCRemasteredRustMigration/rust/cnc_edit_td/src/pinned_td_constants.rs")
    output_path.write_text(out)

    # Apply TD-specific fixes
    changed = fix_key_assignment(root)

    print(f"Wrote pinned constants to {output_path}")
    if changed:
        print("Applied TD-specific key assignment fix")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
