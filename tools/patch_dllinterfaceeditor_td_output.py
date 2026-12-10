#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``DLLInterfaceEditor``
translation needs.

`TIBERIANDAWN/DLLInterfaceEditor.cpp` is the editor-host boundary: map
load by faction/scenario name, cell/template queries, the cell texture
buffer palette expansion into a COM SAFEARRAY, and the scenario-name
sweep. Measured: **497 own live lines** (shipped defines). The closure is
`cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditorstub_td.h`/`.cpp`,
translated with the unit.

What this post-pass does, and why:

1. **Pins the shipped values before any rewrite**: SHAPE_BUFFER_SIZE 131072
   (the EditorMapINIBuffer array size), REFRESH_EOL 32767 (the occupy-list
   terminator compare), TEMPLATE_COUNT 216 / TEMPLATE_NONE 255 (the
   Get_Template_Data bounds), HOUSE_GOOD 0 and SCEN_PLAYER_GDI 0 /
   SCEN_PLAYER_MPLAYER 5 (DEFINES.H orders), SCEN_DIR_WEST 1, SCEN_VAR_A 0,
   GAME_GLYPHX_MULTIPLAYER 5, WINDOW_CUSTOM 6 (TD WindowNumberType order)
   and MEM_CLEAR 2 (MEMFLAG.H).
2. **Routes the four pointer `sprintf` arguments** cpp2rust emits as
   `(ptr).into()` onto `CrtArg::Str(...)` (the int arguments keep their
   `From<i32>` conversion): `cncdata_directory`, `cd_directory`, the
   ScenarioName global array and the scenario-name sweep array.
3. **Routes the two `snprintf` sites** onto crate helpers by format:
   `"%s-%04d"` (string + int) and `"d:\\\\TD_Disk%d_Names.txt"` (one int).
   The helpers format through `cnc_sprintf` and truncate to the
   destination size, NUL-terminating.
4. **Routes the stdio trio** the normaliser leaves as `libc::`: `fopen`/
   `fclose` onto the libcshim `cnc_fopen`/`cnc_fclose`, and the six
   `fprintf(names_file, ...)` sites (the two-string header line and the
   five one-string lines) onto `crate::cnc_editor_fprintf_ss` /
   `crate::cnc_editor_fprintf_s`, with the `*mut ::libc::FILE`
   annotations becoming `*mut c_void`. (Five sites arrive with spaces
   around the callee name; the routing tolerates that spelling.)
5. **Allocator/string helpers** the stub reaches but libcshim does not
   carry: `malloc_unsafe`/`free_unsafe` ride the shim, `calloc_unsafe`
   (pixel buffer, SAFEARRAY data, lazy cells, palette seam) and
   `cnc_strcat` (MixFile Free log) ride crate helpers.

The placement `new(MEM_CLEAR|MEM_REAL) unsigned char[768]` Startup
allocations translate to zeroed Vec leaks with matching `delete[]`
Box drops, so no allocator routing is needed there; the stub's
`operator_new_arr` (over `malloc_unsafe`) is translated but unreached.

Usage: patch_dllinterfaceeditor_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def sub(text, pattern, repl, what, count, flags=0):
    text, n = re.subn(pattern, repl, text, flags=flags)
    if n != count:
        raise SystemExit("patch_dllinterfaceeditor_td: expected %d %s, found %d"
                         % (count, what, n))
    return text


def require(text, pattern, what):
    if not re.search(pattern, text):
        raise SystemExit("patch_dllinterfaceeditor_td: missing pin %s" % what)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. Pins.
    require(text, r"\[c_char; 131072\]", "SHAPE_BUFFER_SIZE 131072")
    require(text, r"\(\*counter\) as i32\) != \(32767\)", "REFRESH_EOL 32767")
    require(text, r"template_type_index\) >= \(216\)", "TEMPLATE_COUNT 216")
    require(text, r"template_type_index\) == \(255\)", "TEMPLATE_NONE 255")
    require(text, r"pub const HousesType_HOUSE_GOOD: HousesType = 0;", "HOUSE_GOOD 0")
    require(text, r"pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;",
            "SCEN_PLAYER_GDI 0")
    require(text, r"pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;",
            "SCEN_PLAYER_MPLAYER 4")
    require(text, r"pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;",
            "SCEN_DIR_WEST 1")
    require(text, r"pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;",
            "SCEN_VAR_A 0")
    require(text, r"pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;",
            "GAME_GLYPHX_MULTIPLAYER 5")
    require(text, r"pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;",
            "WINDOW_CUSTOM 6")
    require(text, r"pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;",
            "MEM_CLEAR 2")

    # 2. Pointer sprintf arguments.
    text = sub(text, r"\(cncdata_directory\)\.into\(\)",
               "CrtArg::Str(cncdata_directory)", "cncdata_directory .into() sites", 1)
    text = sub(text, r"\(cd_directory\)\.into\(\)",
               "CrtArg::Str(cd_directory)", "cd_directory .into() sites", 1)
    text = sub(text, r"\(\(\*ScenarioName_(\d+)_get_mut\(\)\)\.as_mut_ptr\(\)\)\s*\.into\(\)",
               lambda m: "CrtArg::Str((*ScenarioName_%s_get_mut()).as_mut_ptr())" % m.group(1),
               "ScenarioName .into() sites", 1)
    text = sub(text, r"\(scenario_name\s+\.as_mut_ptr\(\)\)\s+\.into\(\)",
               "CrtArg::Str(scenario_name.as_mut_ptr())",
               "scenario_name .into() sites", 1)

    # 3. snprintf routing by format literal.
    sites = [m.start() for m in re.finditer(r"cnc_snprintf\(", text)]
    if len(sites) != 2:
        raise SystemExit("patch_dllinterfaceeditor_td: expected 2 cnc_snprintf "
                         "sites, found %d" % len(sites))
    out = []
    last = 0
    routed = {"sd": 0, "d": 0}
    for start in sites:
        window = text[start:start + 400]
        if 'c"%s-%04d"' in window:
            name = "crate::cnc_editor_snprintf_sd"
            routed["sd"] += 1
        elif "TD_Disk%d_Names.txt" in window:
            name = "crate::cnc_editor_snprintf_d"
            routed["d"] += 1
        else:
            raise SystemExit("patch_dllinterfaceeditor_td: unrecognised "
                             "cnc_snprintf site at %d" % start)
        out.append(text[last:start])
        out.append(name + "(")
        last = start + len("cnc_snprintf(")
    out.append(text[last:])
    text = "".join(out)
    if routed != {"sd": 1, "d": 1}:
        raise SystemExit("patch_dllinterfaceeditor_td: snprintf routing %r" % routed)

    # 4. stdio trio.
    text = sub(text, r"libc::fopen\(", "cnc_fopen(", "libc::fopen sites", 1)
    text = sub(text, r"libc::fclose\(", "cnc_fclose(", "libc::fclose sites", 1)
    fsites = [(m.start(), m.end()) for m in re.finditer(r"libc::\s*fprintf\s*\(", text)]
    if len(fsites) != 6:
        raise SystemExit("patch_dllinterfaceeditor_td: expected 6 fprintf "
                         "sites, found %d" % len(fsites))
    out = []
    last = 0
    routed = {"s": 0, "ss": 0, "0": 0}
    for start, end in fsites:
        window = text[start:start + 400]
        if "--------------%s-------------- %s" in window:
            name = "crate::cnc_editor_fprintf_ss"
            routed["ss"] += 1
        elif 'c"\\n"' in window and "%s" not in window:
            name = "crate::cnc_editor_fprintf_0"
            routed["0"] += 1
        else:
            name = "crate::cnc_editor_fprintf_s"
            routed["s"] += 1
        out.append(text[last:start])
        out.append(name + "(")
        last = end
    out.append(text[last:])
    text = "".join(out)
    if routed != {"s": 4, "ss": 1, "0": 1}:
        raise SystemExit("patch_dllinterfaceeditor_td: fprintf routing %r" % routed)
    text = sub(text, r"\*mut ::libc::FILE", "*mut c_void", "::libc::FILE sites", 7)

    # 5. Allocator/string helpers.
    text = sub(text, r"malloc_unsafe\(", "cnc_malloc(", "malloc_unsafe sites", 2)
    text = sub(text, r"free_unsafe\(", "cnc_free(", "free_unsafe sites", 1)
    text = sub(text, r"calloc_unsafe\(", "crate::cnc_editor_calloc(",
               "calloc_unsafe sites", 5)
    text = sub(text, r"cnc_strcat\(", "crate::cnc_editor_strcat(",
               "cnc_strcat sites", 2)

    if "libc::" in text or "cnc_snprintf(" in text:
        raise SystemExit("patch_dllinterfaceeditor_td: unrouted libc/snprintf remains")
    if text.count(".into()") != 5:
        raise SystemExit("patch_dllinterfaceeditor_td: expected 5 int .into() "
                         "sites left, found %d" % text.count(".into()"))

    dst.write_text(text)
    print("patch_dllinterfaceeditor_td: ok")


if __name__ == "__main__":
    main()
