#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``DLLInterfaceEditor``
translation needs.

`REDALERT/DLLInterfaceEditor.cpp` is the editor-host boundary: map load by
faction/scenario name, cell/template queries, the texture-buffer palette
expansion into a COM SAFEARRAY, and the scenario-name sweep. Measured:
**511 own live lines** (shipped defines). The closure is
`cpp/extracted/dllinterfaceeditor/dllinterfaceeditorstub.h`/`.cpp`,
translated with the unit.

What this post-pass does, and why:

1. **Pins the shipped values before any rewrite**: SHAPE_BUFFER_SIZE 131072
   (the EditorMapINIBuffer array size), REFRESH_EOL 32767 (the occupy-list
   terminator compare), TEMPLATE_COUNT 401 / TEMPLATE_NONE 65535 (the
   Get_Template_Data bounds), HOUSE_GOOD 8 and SCEN_PLAYER_SPAIN 0 /
   SCEN_PLAYER_MPLAYER 5 (DEFINES.H orders), SCEN_DIR_EAST 0 / WEST 1,
   SCEN_VAR_A 0, WINDOW_CUSTOM 7 (RA WindowNumberType order).
2. **Routes the eleven pointer `sprintf` arguments** cpp2rust emits as
   `(ptr).into()` onto `CrtArg::Str(...)` (the int arguments keep their
   `From<i32>` conversion): the `cncdata_directory` local (x3), the CD path
   globals (x3), the `content_directory` array/pointer (x4) and the
   scenario-name array (x1).
3. **Routes the two `snprintf` sites** onto crate helpers by format:
   `"%s.ini"` (one string argument) and `"%s-%04d"` (string + int). The
   helpers format through `cnc_sprintf` and truncate to the destination
   size, NUL-terminating.
4. **Routes the stdio trio** the normaliser leaves as `libc::`: `fopen`/
   `fclose` onto the libcshim `cnc_fopen`/`cnc_fclose`, and the single
   `fprintf(names_file, "%s\\n", scenario_name)` onto
   `crate::cnc_editor_fprintf_s`, with the `*mut ::libc::FILE` annotations
   becoming `*mut c_void`.

Usage: patch_dllinterfaceeditor_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def sub(text, pattern, repl, what, count, flags=0):
    text, n = re.subn(pattern, repl, text, flags=flags)
    if n != count:
        raise SystemExit("patch_dllinterfaceeditor: expected %d %s, found %d"
                         % (count, what, n))
    return text


def require(text, pattern, what):
    if not re.search(pattern, text):
        raise SystemExit("patch_dllinterfaceeditor: missing pin %s" % what)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. Pins.
    require(text, r"\[c_char; 131072\]", "SHAPE_BUFFER_SIZE 131072")
    require(text, r"\(\*counter\) as i32\) != \(32767\)", "REFRESH_EOL 32767")
    require(text, r"template_type_index\) >= \(401\)", "TEMPLATE_COUNT 401")
    require(text, r"template_type_index\) == \(65535\)", "TEMPLATE_NONE 65535")
    require(text, r"pub const HousesType_HOUSE_GOOD: HousesType = 8;", "HOUSE_GOOD 8")
    require(text, r"pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;",
            "SCEN_PLAYER_SPAIN 0")
    require(text, r"pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;",
            "SCEN_PLAYER_MPLAYER 5")
    require(text, r"pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;",
            "SCEN_DIR_WEST 1")
    require(text, r"pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;",
            "SCEN_VAR_A 0")
    require(text, r"pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;",
            "WINDOW_CUSTOM 7")

    # 2. Pointer sprintf arguments.
    text = sub(text, r"\(cncdata_directory\)\.into\(\)",
               "CrtArg::Str(cncdata_directory)", "cncdata_directory .into() sites", 3)
    text = sub(text, r"\(\*CD[123]Path_\d+_get_mut\(\)\)\.into\(\)",
               lambda m: "CrtArg::Str(*%s)" % m.group(0)[len("(*"):-len(").into()")],
               "CD path .into() sites", 3)
    text = sub(text, r"\(\(\*content_directory\)\.as_mut_ptr\(\)\)\.into\(\)",
               "CrtArg::Str((*content_directory).as_mut_ptr())",
               "content_directory pointer .into() sites", 1)
    text = sub(text, r"\(content_directory\.as_mut_ptr\(\)\)\.into\(\)",
               "CrtArg::Str(content_directory.as_mut_ptr())",
               "content_directory array .into() sites", 3)
    text = sub(text, r"\(scenario_name\s+\.as_mut_ptr\(\)\)\s+\.into\(\)",
               "CrtArg::Str(scenario_name.as_mut_ptr())",
               "scenario_name .into() sites", 1)

    # 3. snprintf routing by format literal.
    sites = [m.start() for m in re.finditer(r"cnc_snprintf\(", text)]
    if len(sites) != 2:
        raise SystemExit("patch_dllinterfaceeditor: expected 2 cnc_snprintf "
                         "sites, found %d" % len(sites))
    out = []
    last = 0
    routed = {"s": 0, "sd": 0}
    for start in sites:
        window = text[start:start + 400]
        if 'c"%s.ini"' in window:
            name = "crate::cnc_editor_snprintf_s"
            routed["s"] += 1
        elif 'c"%s-%04d"' in window:
            name = "crate::cnc_editor_snprintf_sd"
            routed["sd"] += 1
        else:
            raise SystemExit("patch_dllinterfaceeditor: unrecognised "
                             "cnc_snprintf site at %d" % start)
        out.append(text[last:start])
        out.append(name + "(")
        last = start + len("cnc_snprintf(")
    out.append(text[last:])
    text = "".join(out)
    if routed != {"s": 1, "sd": 1}:
        raise SystemExit("patch_dllinterfaceeditor: snprintf routing %r" % routed)

    # 4. stdio trio.
    text = sub(text, r"libc::fopen\(", "cnc_fopen(", "libc::fopen sites", 1)
    text = sub(text, r"libc::fclose\(", "cnc_fclose(", "libc::fclose sites", 1)
    text = sub(text, r"libc::fprintf\(", "crate::cnc_editor_fprintf_s(",
               "libc::fprintf sites", 1)
    text = sub(text, r"\*mut ::libc::FILE", "*mut c_void", "::libc::FILE sites", 2)

    # 5. Allocator/string helpers the stub reaches but libcshim does not
    #    carry: malloc/free ride the shim, calloc/strcat ride crate helpers.
    text = sub(text, r"malloc_unsafe\(", "cnc_malloc(", "malloc_unsafe sites", 1)
    text = sub(text, r"free_unsafe\(", "cnc_free(", "free_unsafe sites", 1)
    text = sub(text, r"calloc_unsafe\(", "crate::cnc_editor_calloc(",
               "calloc_unsafe sites", 3)
    text = sub(text, r"cnc_strcat\(", "crate::cnc_editor_strcat(",
               "cnc_strcat sites", 2)

    if "libc::" in text or "cnc_snprintf(" in text:
        raise SystemExit("patch_dllinterfaceeditor: unrouted libc/snprintf remains")
    if text.count(".into()") != 4:
        raise SystemExit("patch_dllinterfaceeditor: expected 4 int .into() "
                         "sites left, found %d" % text.count(".into()"))

    dst.write_text(text)
    print("patch_dllinterfaceeditor: ok")


if __name__ == "__main__":
    main()
