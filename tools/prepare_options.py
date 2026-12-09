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
SOURCE_REQUIRED = ('Volume(".40")','ScoreVolume(".25")','Brightness(fixed::_1_2)',
 'Tint(fixed::_1_2)','Saturation(fixed::_1_2)','Contrast(fixed::_1_2)',
 'GameSpeed(3)','ScrollRate(3)','IsPaletteScroll(true)')
STUB_REQUIRED = ("class INIClass {","class CCFileClass {","typedef struct RemapControlType"
 if False else "#define CONFIG_FILE_NAME","#define CC_MOUSE_COLOR 16",
 "#define VOC_BEEP 62","inline RGBClass::operator HSVClass","inline HSVClass::operator RGBClass",
 "static PaletteClass OriginalPalette")
CLANG = ("clang++","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED")
def strip_comments(text):
    text = re.sub(r"/\*.*?\*/","",text,flags=re.S); return re.sub(r"//[^\n]*","",text)
def compile_errors(root):
    out = subprocess.run(list(CLANG)+["-I",str(root),"-isystem",str(REPO/"cpp"/"win32shim"),
        "-fsyntax-only",str(root/"options.cpp")],capture_output=True,text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)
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
    print("prepare_options: %s is prepared (0 compile errors)" % root)
    return 0
if __name__ == "__main__": raise SystemExit(main())
