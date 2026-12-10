#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/IOMAP.CPP (cnc_iomap_td).

Asserts the shipped shape, then:
  * flattens the inheritance chain GScreenClass -> MapClass ->
    DisplayClass -> RadarClass -> PowerClass -> SidebarClass ->
    TabClass -> HelpClass -> ScrollClass -> MouseClass (cpp2rust
    drops base fields; the flattened layout matches the C++ base-first
    layout at every level);
  * rewrites the LazyCell globals (Map, LastTheater, CellTriggers) to
    stable `_get_mut()` accessors defined at the end of this file;
  * renames the suffixed free recorders (As_Object, As_Trigger,
    Read_Object, Write_Object, Reset_Theater_Shapes) to stable names;
  * casts the implicit upcasts along the chain.

Usage: patch_iomap_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_iomap_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_iomap_td_output: struct %s not found" % name)
    return m.group(1)


CHAIN = [
    ("GScreenClass", None),
    ("MapClass", "GScreenClass"),
    ("DisplayClass", "MapClass"),
    ("RadarClass", "DisplayClass"),
    ("PowerClass", "RadarClass"),
    ("SidebarClass", "PowerClass"),
    ("TabClass", "SidebarClass"),
    ("HelpClass", "TabClass"),
    ("ScrollClass", "HelpClass"),
    ("MouseClass", "ScrollClass"),
]


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. Flatten the chain cumulatively (capture originals first).
    originals = {}
    for name, _base in CHAIN:
        m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
        if m is None and name != "GScreenClass":
            # empty structs: `pub struct X {}`
            if re.search(r"pub struct %s \{\}" % name, text):
                originals[name] = ""
                continue
            raise SystemExit("patch_iomap_td_output: struct %s not found" % name)
        originals[name] = m.group(1) if m else ""
    cumulative = {}
    acc = ""
    for name, base in CHAIN:
        acc = (acc + "\n" + originals[name]) if acc and originals[name] else (acc or originals[name])
        cumulative[name] = acc
    for name, _base in CHAIN:
        if name == "GScreenClass":
            continue
        body = cumulative[name]
        if originals[name]:
            old = "pub struct %s {\n%s\n}" % (name, originals[name])
        else:
            old = "pub struct %s {}" % name
        new = "pub struct %s {\n%s\n}" % (name, body) if body else "pub struct %s {}" % name
        if old != new:
            text = replace_n(text, old, new, 1, "%s flatten" % name)

    # 2. Stable free-function names.
    for prefix, stable in (("As_Object_", "As_Object"),
                           ("As_Trigger_", "As_Trigger"),
                           ("Read_Object_", "Read_Object"),
                           ("Write_Object_", "Write_Object"),
                           ("Reset_Theater_Shapes_", "Reset_Theater_Shapes"),
                           ("GlyphX_Debug_Print_", "GlyphX_Debug_Print")):
        pat = re.compile(r"\b%s\d+\b" % re.escape(prefix))
        if not pat.findall(text):
            raise SystemExit("patch_iomap_td_output: %s* not found" % prefix)
        text = pat.sub(stable, text)

    # 3. Globals: LazyCell accesses -> stable accessors.
    globals_map = [
        ("Map", "MouseClass"),
        ("LastTheater", "TheaterType"),
        ("CellTriggers", "*mut *mut TriggerClass"),
    ]
    for name, _ty in globals_map:
        found = sorted(set(re.findall(r"\b%s_\d+\b" % name, text)))
        if len(found) != 1:
            raise SystemExit("patch_iomap_td_output: global %s suffixes %r" % (name, found))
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
            raise SystemExit("patch_iomap_td_output: %s remains" % suffixed)
    if re.search(r"LazyCell::force_mut\(", text):
        raise SystemExit("patch_iomap_td_output: LazyCell::force_mut remains")

    # 4. Upcasts at call sites along the chain.
    for name, base in CHAIN:
        if base is None:
            continue
        text = re.sub(r"(%s::\w+\()(\s*this\b)" % base,
                      r"\1\2 as *mut %s" % base, text)
        text = re.sub(r"(%s::\w+\()(\s*&raw mut \(\*this\))" % base,
                      r"\1(\2 as *mut %s)" % base, text)
        text = re.sub(r"(%s::\w+\()(\s*&raw const \(\*this\))" % base,
                      r"\1(\2 as *const %s)" % base, text)

    # 5. Publish VectorClass storage for the crate wrapper.
    text = replace_n(text, "pub struct VectorClass_CellClass_ {\n    Data:",
                     "pub struct VectorClass_CellClass_ {\n    pub Data:", 1,
                     "publish VectorClass.Data")
    text = replace_n(text, "\n    Count_: i32,\n    Capacity_: i32,\n}",
                     "\n    pub Count_: i32,\n    pub Capacity_: i32,\n}", 1,
                     "publish VectorClass counts")

    # SEEK_* constants: cpp2rust spells them through the libc crate,
    # which this crate does not link; the stdio values are pinned.
    for name, val in (("SEEK_SET", "0"), ("SEEK_CUR", "1"), ("SEEK_END", "2")):
        text = replace_n(text, "::libc::%s" % name, val, 1, name)

    # Map[0] upcast inside CellClass::Decode_Pointers.
    text, n = re.subn(r"(MapClass::operator_index_3\(\s*)&raw mut \(\*Map_get_mut\(\)\)",
                      r"\1(&raw mut (*Map_get_mut()) as *mut MapClass)", text)
    if n != 2:
        raise SystemExit("patch_iomap_td_output: Map upcast sites found %d, want 2" % n)

    accessor_lines = []
    for name, ty in globals_map:
        accessor_lines.append(
            "pub static mut %s: %s = unsafe { std::mem::zeroed() };\n"
            "#[allow(non_snake_case)]\npub unsafe fn %s_get_mut() -> &'static mut %s { &mut *&raw mut %s }\n"
            % (name, ty, name, ty, name))
    text += "\n// Stable globals (patch_iomap_td_output).\n" + "".join(accessor_lines)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
