#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/IOMAP.CPP (cnc_iomap).

Asserts the shipped shape, then:
  * flattens DisplayClass (MapClass fields) and MouseClass
    (MapClass+DisplayClass fields) -- cpp2rust drops base fields; the
    flattened layout matches the C++ base-first layout;
  * rewrites the placement-new `MouseClass(NoInitClass())` in
    `MouseClass::Load` to the shipped NoInit semantics (only the
    Array vector is reconstructed; loaded scalars survive);
  * rewrites the LazyCell globals (Scen, LastTheater) to stable
    `_get_mut()` accessors defined at the end of this file;
  * renames the suffixed free recorders (As_Object,
    Reset_Theater_Shapes) to stable names;
  * casts the implicit upcasts (MouseClass->DisplayClass->MapClass).

Usage: patch_iomap_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_iomap_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_iomap_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    map_fields = struct_fields(text, "MapClass")
    display_fields = struct_fields(text, "DisplayClass")
    text = replace_n(text,
        "pub struct DisplayClass {\n%s\n}" % display_fields,
        "pub struct DisplayClass {\n%s\n%s\n}" % (map_fields, display_fields),
        1, "DisplayClass flatten")
    text = replace_n(text,
        "pub struct MouseClass {}",
        "pub struct MouseClass {\n%s\n%s\n}" % (map_fields, display_fields),
        1, "MouseClass flatten")

    # Placement-new in MouseClass::Load: shipped NoInit ctor chain only
    # reconstructs Array (MapClass(NoInit) : Array(x)); every other
    # loaded scalar must survive into Alloc_Cells/Init_Cells.
    text = replace_n(text,
        """        {
            let __p: *mut MouseClass = Box::leak(Box::new(std::mem::zeroed()));
            {
                let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                MouseClass::construct_1(__p, &mut __tmp_0)
            };
            __p
        };""",
        """        VectorClass_CellClass_::construct_1(
            &raw mut (*(this as *mut MapClass)).Array, std::ptr::null());""",
        1, "Load placement-new")

    # Stable free-function names.
    for prefix, stable in (("As_Object_", "As_Object"),
                           ("Reset_Theater_Shapes_", "Reset_Theater_Shapes")):
        pat = re.compile(r"\b%s\d+\b" % re.escape(prefix))
        if not pat.findall(text):
            raise SystemExit("patch_iomap_output: %s* not found" % prefix)
        text = pat.sub(stable, text)

    # Globals: LazyCell accesses -> stable accessors.
    globals_map = [
        ("Scen", "ScenarioClass"),
        ("LastTheater", "TheaterType"),
    ]
    for name, _ty in globals_map:
        found = sorted(set(re.findall(r"\b%s_\d+\b" % name, text)))
        if len(found) != 1:
            raise SystemExit("patch_iomap_output: global %s suffixes %r" % (name, found))
        suffixed = found[0]
        text = re.sub(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)\)" % re.escape(suffixed),
            "(*%s_get_mut())" % name, text, flags=re.S)
        text = re.sub(r"&mut \*&raw mut %s\b" % re.escape(suffixed),
                      "%s_get_mut()" % name, text)
        text = re.sub(
            r"std::cell::LazyCell::force_mut\(\s*%s_get_mut\(\),?\s*\)" % name,
            "%s_get_mut()" % name, text)
        if suffixed in text:
            raise SystemExit("patch_iomap_output: %s remains" % suffixed)
    if re.search(r"LazyCell::force_mut\(", text):
        raise SystemExit("patch_iomap_output: LazyCell::force_mut remains")

    # Upcasts at call sites.
    text = re.sub(r"(MapClass::\w+\()(\s*this\b)",
                  r"\1\2 as *mut MapClass", text)
    text = re.sub(r"(MapClass::\w+\()(\s*&raw mut \(\*this\))",
                  r"\1(\2 as *mut MapClass)", text)
    text = re.sub(r"(MapClass::\w+\()(\s*&raw const \(\*this\))",
                  r"\1(\2 as *const MapClass)", text)
    text = re.sub(r"(DisplayClass::\w+\()(\s*this\b)",
                  r"\1\2 as *mut DisplayClass", text)


    # --- publish VectorClass storage for the crate wrapper -------------------
    text = replace_n(text, "pub struct VectorClass_CellClass_ {\n    Data:",
                     "pub struct VectorClass_CellClass_ {\n    pub Data:", 1,
                     "publish VectorClass.Data")
    text = replace_n(text, "\n    Count_: i32,\n    Capacity_: i32,\n}",
                     "\n    pub Count_: i32,\n    pub Capacity_: i32,\n}", 1,
                     "publish VectorClass counts")

    accessor_lines = []
    for name, ty in globals_map:
        accessor_lines.append(
            "pub static mut %s: %s = unsafe { std::mem::zeroed() };\n"
            "#[allow(non_snake_case)]\npub unsafe fn %s_get_mut() -> &'static mut %s { &mut *&raw mut %s }\n"
            % (name, ty, name, ty, name))
    text += "\n// Stable globals (patch_iomap_output).\n" + "".join(accessor_lines)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
