#!/usr/bin/env python3
"""Normalise the ``options`` extraction for cpp2rust (Red Alert twin)."""
import re, subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "options"
MEMBERS = ("OptionsClass::OptionsClass","OptionsClass::One_Time","OptionsClass::Process",
 "OptionsClass::Set_Shuffle","OptionsClass::Set_Repeat","OptionsClass::Set_Score_Volume",
 "OptionsClass::Set_Sound_Volume","OptionsClass::Set_Brightness","OptionsClass::Get_Brightness",
 "OptionsClass::Set_Saturation","OptionsClass::Get_Saturation","OptionsClass::Set_Contrast",
 "OptionsClass::Get_Contrast","OptionsClass::Set_Tint","OptionsClass::Get_Tint",
 "OptionsClass::Adjust_Palette","OptionsClass::Load_Settings","OptionsClass::Save_Settings",
 "OptionsClass::Set","OptionsClass::Normalize_Delay","OptionsClass::Fixup_Palette",
 "OptionsClass::Normalize_Volume")
SOURCE_REQUIRED = ('Volume(".40")','ScoreVolume(".25")','MultiScoreVolume("0")','Brightness(fixed::_1_2)',
 'Tint(fixed::_1_2)','Saturation(fixed::_1_2)','Contrast(fixed::_1_2)',
 'GameSpeed(3)','ScrollRate(3)','IsPaletteScroll(true)')
STUB_REQUIRED = ("class INIClass {","class CCFileClass {","typedef struct RemapControlType"
 if False else "#define CONFIG_FILE_NAME","#define CC_MOUSE_COLOR 16",
 "#define VOC_BEEP 62","#define FIXIT_VERSION_3","class SessionClass {",
 "extern SessionClass Session","inline RGBClass::operator HSVClass","inline HSVClass::operator RGBClass",
 "static PaletteClass OriginalPalette")
CLANG = ("clang++","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED")
def strip_comments(text):
    text = re.sub(r"/\*.*?\*/","",text,flags=re.S); return re.sub(r"//[^\n]*","",text)
def compile_errors(root):
    out = subprocess.run(list(CLANG)+["-I",str(root),"-isystem",str(REPO/"cpp"/"win32shim"),
        "-fsyntax-only",str(root/"options.cpp")],capture_output=True,text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)
def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `OPTIONS.H:91-94` declares `OptionsClass`'s four flag members as one
    contiguous `unsigned` run: `AutoScroll:1`, `IsScoreRepeat:1`,
    `IsScoreShuffle:1`, `IsPaletteScroll:1`. MSVC x86 packs a contiguous
    same-type run into ONE unsigned allocation unit, so the four flags share
    a single 32-bit word (AutoScroll in bit 0 through IsPaletteScroll in bit
    3) -- exactly one `unsigned` wide. The translator lowers each flag to a
    full `u32`, which inflates `OptionsClass` by 12 bytes and shifts every
    `Key*` hotkey field off its shipped offset; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers the run back to one
    `pub Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped layout.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized options block on disk.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "options.h")
    want = ["AutoScroll", "IsScoreRepeat", "IsScoreShuffle", "IsPaletteScroll"]
    opts = [e for e in scanned
            if e.get("struct_name") == "OptionsClass"
            and [f["name"] for f in e["fields"]] == want]
    if (len(opts) != 1 or opts[0]["status"] != "ok"
            or opts[0]["storage"] != "u32" or opts[0]["total_bits"] != 4):
        raise SystemExit(
            "prepare_options: expected one ok OptionsClass 4-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in opts])
    widths = [(f["name"], f["width"], f["offset"]) for f in opts[0]["fields"]]
    if widths != [("AutoScroll", 1, 0), ("IsScoreRepeat", 1, 1),
                  ("IsScoreShuffle", 1, 2), ("IsPaletteScroll", 1, 3)]:
        raise SystemExit(
            "prepare_options: OptionsClass flag widths moved: %s" % (widths,))
    (root / "bitfields.json").write_text(
        __import__("json").dumps(opts, indent=2) + "\n")

def main():
    root = Path(sys.argv[1]) if len(sys.argv)>1 else DEFAULT
    cpp = root/"options.cpp"; text = cpp.read_text()
    text = re.sub(r'#include\s+"function\.h"','#include "options.h"',text)
    cpp.write_text(text)
    header = root/"options.h"; text = header.read_text()
    if '#include "optionsstub.h"' not in text:
        text = text.replace("#ifndef OPTIONS_H\n#define OPTIONS_H",
            '#ifndef OPTIONS_H\n#include "optionsstub.h"\n#define OPTIONS_H',1)
        header.write_text(text)
    cpp = cpp.read_text(); header_text = header.read_text(); stub = (root/"optionsstub.h").read_text()
    for m in MEMBERS:
        if m not in cpp: raise SystemExit("prepare_options: %s did not survive" % m)
    for s in SOURCE_REQUIRED:
        if s not in cpp: raise SystemExit("prepare_options: default %r did not survive" % s)
    for s in STUB_REQUIRED:
        if s not in stub: raise SystemExit("prepare_options: stub missing %r" % s)
    stripped = strip_comments(stub)
    if re.search(r"\bfunction\.h\b", cpp+header_text+stripped):
        raise SystemExit("prepare_options: the umbrella survived")
    if compile_errors(root):
        raise SystemExit("prepare_options: the extraction still has compile errors")
    write_bitfield_manifest(root)
    print("prepare_options: %s is prepared (0 compile errors)" % root)
    return 0
if __name__ == "__main__": raise SystemExit(main())
