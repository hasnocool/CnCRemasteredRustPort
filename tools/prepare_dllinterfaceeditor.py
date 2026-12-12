#!/usr/bin/env python3
"""Prepare the ``dllinterfaceeditor`` (REDALERT/DLLInterfaceEditor.cpp)
extraction for cpp2rust.

Measured with `tools/measure_units.py --defines shipped
REDALERT/DLLInterfaceEditor.cpp`: **511 own live lines**. The shipped TU
includes `function.h`, `externs.h`, `DLLInterface.h`, `Gadget.h`,
`defines.h`, `SidebarGlyphx.h`, `mixfile.h` and `ccini.H`; the umbrella
closure is the recorded wall (clang++ 2270 errors, cpp2rust abort at
`win32lib/ddraw.h:46 CLSID_DirectDraw` — Lane H1). The stub-header route
every migrated unit uses applies here directly: `dllinterfaceeditorstub.h`
supplies the flattened reached slice (Map/Scen/Cell/Template/CCFile/CCINI/
MFCD/GraphicBuffer/GraphicViewPort/Palette recorders over scripted state,
the malloc-backed SAFEARRAY surface, and DLL_Startup), and the extraction
is the pristine file verbatim apart from routing:

1. `function.h` -> `dllinterfaceeditor.h` (the routing header);
2. the other six umbrella includes dropped (the stub carries them).

What this pre-pass does, deterministically from the pristine source:

1. derives `dllinterfaceeditor.cpp` with exactly that routing and asserts
   the extraction on disk is byte-identical to the derivation;
2. asserts the shipped constants the stub pins: SHAPE_BUFFER_SIZE and
   REFRESH_EOL (DEFINES.H), MAP_MAX_CELL_WIDTH/HEIGHT 128 (DLLInterface.h
   else-branch: the shipped RA defines carry no TIBERIAN_DAWN),
   TEMPLATE_COUNT 401 / TEMPLATE_NONE 65535 (DEFINES.H TemplateType with
   FIXIT_ANTS defined), the HousesType/Scenario* orders, WINDOW_CUSTOM,
   the WindowList indices (WIN32LIB/WW_WIN.H) and CELL_COMPOSITE;
3. asserts every shipped definition survived the routing;
4. compiles both translation units to 0 errors under the exact flags
   `regen_dllinterfaceeditor.sh` uses.

Usage: prepare_dllinterfaceeditor.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dllinterfaceeditor"
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"
PRISTINE = RA / "DLLInterfaceEditor.cpp"

MEMBERS = (
    "CNC_Editor_Startup()",
    "CNC_Editor_Cleanup()",
    "CNC_Editor_Load_Mix_Files()",
    "CNC_Editor_Setup_Content_Directory(char* cncdata_directory, int CD, char (&content_directory)[_MAX_PATH])",
    "CNC_Editor_Load_Map(",
    "CNC_Editor_Load_Map_By_Scenario_Name(",
    "int LoadScenario()",
    "CNC_Editor_Clear_Map()",
    "CNC_Editor_Get_Map_Stats(int& map_width, int& map_height, int& theater)",
    "CNC_Editor_Get_Cell_Data_By_Index(int cell_index, char* cell_name, cnc_ulong cell_name_size, int& template_type, int& template_icon_index)",
    "CNC_Editor_Get_Cell_Data(int x, int y, char* cell_name, cnc_ulong cell_name_size, int& template_type, int& template_icon_index)",
    "CNC_Editor_Get_Cell_Texture_Buffer(int x, int y, int& out_width, int& out_height, SAFEARRAY*& out_texture_array)",
    "CNC_Editor_Get_Template_Data(int template_type_index, SAFEARRAY*& template_points)",
    "CNC_Editor_Get_Scenario_Names(char* cncdata_directory)",
)

STUB_REQUIRED = (
    "class MapClass {",
    "class CellClass {",
    "class CCFileClass {",
    "class CCINIClass {",
    "class MFCD {",
    "class ScenarioClass {",
    "class TemplateTypeClass {",
    "class GraphicBufferClass {",
    "class GraphicViewPortClass {",
    "class PaletteClass {",
    "extern ScenarioClass Scen;",
    "extern MapClass Map;",
    "extern PaletteClass GamePalette;",
    "typedef struct tagSAFEARRAY {",
    "SAFEARRAY *SafeArrayCreate(",
    "int DLL_Startup(const char *command_line);",
    "void Stub_ResetRecorders(void);",
    "#define SHAPE_BUFFER_SIZE 131072L",
    "#define REFRESH_EOL 32767",
    "#define MAP_MAX_CELL_WIDTH 128",
    "#define TEMPLATE_COUNT 401",
    "#define TEMPLATE_NONE 65535",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")

DROPPED = (
    '#include "externs.h"\n',
    '#include "DLLInterface.h"\n',
    '#include "Gadget.h"\n',
    '#include "defines.h" // VOC_COUNT, VOX_COUNT\n',
    '#include "SidebarGlyphx.h"\n',
    '#include\t"mixfile.h"\n',
    '#include "ccini.H"\n',
)


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def compile_all(root):
    for name in ("dllinterfaceeditorstub.cpp", "dllinterfaceeditor.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_dllinterfaceeditor: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    pristine = PRISTINE.read_bytes().decode("latin-1")
    defines = (RA / "DEFINES.H").read_text(errors="replace")
    dllh = (RA / "DLLInterface.h").read_text(errors="replace")
    ww_win = (RA / "WIN32LIB" / "WW_WIN.H").read_text(errors="replace")
    inline = (RA / "INLINE.H").read_text(errors="replace")

    require(defines, r"#define\s+SHAPE_BUFFER_SIZE\s+131072L", "SHAPE_BUFFER_SIZE 131072 (DEFINES.H)")
    require(defines, r"#define\s+REFRESH_EOL\s+32767", "REFRESH_EOL 32767 (DEFINES.H)")
    require(defines, r"#define\s+FIXIT_ANTS\b", "FIXIT_ANTS defined (DEFINES.H)")
    require(defines, r"TEMPLATE_NONE=65535", "TEMPLATE_NONE 65535 (DEFINES.H)")
    require(defines, r"HOUSE_SPAIN,", "HOUSE_SPAIN first house (DEFINES.H)")
    require(defines, r"SCEN_PLAYER_SPAIN,", "SCEN_PLAYER_SPAIN (DEFINES.H)")
    require(defines, r"SCEN_DIR_WEST,", "SCEN_DIR_WEST (DEFINES.H)")
    require(defines, r"SCEN_VAR_A,", "SCEN_VAR_A (DEFINES.H)")
    require(defines, r"WINDOW_CUSTOM,", "WINDOW_CUSTOM (DEFINES.H)")
    require(defines, r"typedef signed short\s+CELL;", "CELL signed short (DEFINES.H)")
    require(defines, r"unsigned X:7;", "CELL_COMPOSITE X:7 (DEFINES.H)")
    require(dllh, r"#define MAP_MAX_CELL_WIDTH 128", "MAP_MAX_CELL_WIDTH 128 (DLLInterface.h)")
    require(dllh, r"#define MAP_MAX_CELL_HEIGHT 128", "MAP_MAX_CELL_HEIGHT 128 (DLLInterface.h)")
    require(ww_win, r"WINDOWX,", "WINDOWX index 0 (WW_WIN.H)")
    require(inline, r"inline CELL XY_Cell\(int x, int y\)", "XY_Cell (INLINE.H)")

    # TEMPLATE_COUNT: count TemplateType entries before TEMPLATE_COUNT
    # (FIXIT_ANTS defined in DEFINES.H, so TEMPLATE_HILL01 counts).
    lines = defines.splitlines()
    for i, line in enumerate(lines):
        if "TEMPLATE_COUNT" in line:
            start = i
            while "enum" not in lines[start]:
                start -= 1
            count = 0
            for j in range(start, i):
                if re.match(r"\s*TEMPLATE_[A-Z0-9_]+\s*(=|,)", lines[j]):
                    count += 1
            if count != 401:
                print("MISSING: TEMPLATE_COUNT 401, counted %d (DEFINES.H)" % count,
                      file=sys.stderr)
                raise SystemExit(1)
            break

    derived = pristine
    if '#include\t"function.h"\n' not in derived:
        print("MISSING: function.h include (pristine)", file=sys.stderr)
        raise SystemExit(1)
    derived = derived.replace('#include\t"function.h"\n',
                              '#include "dllinterfaceeditor.h"\n', 1)
    for old in DROPPED:
        if old not in derived:
            print("MISSING: dropped include %r (pristine)" % old, file=sys.stderr)
            raise SystemExit(1)
        derived = derived.replace(old, "", 1)
    derived = pin_long(derived)

    extracted = (root / "dllinterfaceeditor.cpp").read_bytes().decode("latin-1")
    if extracted != derived:
        print("prepare_dllinterfaceeditor: extraction is not the pristine "
              "file with routing only", file=sys.stderr)
        raise SystemExit(1)

    for member in MEMBERS:
        if member not in extracted:
            print("MISSING: shipped definition %s" % member, file=sys.stderr)
            raise SystemExit(1)

    stub_h = (root / "dllinterfaceeditorstub.h").read_text(errors="replace")
    for required in STUB_REQUIRED:
        if required not in stub_h:
            print("MISSING: stub surface %s" % required, file=sys.stderr)
            raise SystemExit(1)

    compile_all(root)
    print("prepare_dllinterfaceeditor: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
