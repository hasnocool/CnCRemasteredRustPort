#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/VORTEX.CPP (cnc_vortex).

  * flattens GraphicBufferClass over GraphicViewPortClass and the
    ObjectClass -> TechnoClass -> BuildingClass chain (cpp2rust
    drops base fields; flattened layouts match the C++ base-first
    layout);
  * widens ChronalVortexClass's private fields for the crate ABI
    snapshot;
  * reroutes the CCFileClass ctor's `snprintf("%s", ...)` to
    `cnc_sprintf`;
  * casts the RenderBuffer upcast at the Coordinate_Remap call.

Usage: patch_vortex_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_vortex_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_vortex_output: struct %s not found" % name)
    return m.group(1)

def pack_vortex_flags(text):
    # REDALERT/VORTEX.H:188,193,198,203: four signed `int :1` in one
    # word, in declaration order, immediately before Theater. Reads
    # sign-extend the bit (-1/0), as a shipped signed bitfield promotes.
    fields = (("Active", 0), ("StartShutdown", 1), ("StartHiding", 2), ("Hidden", 3))
    bits = dict(fields)
    text = replace_n(text,
        "    pub Active: i32,\n    pub StartShutdown: i32,\n    pub StartHiding: i32,\n    pub Hidden: i32,\n",
        "    pub VortexFlags: i32,\n", 1, "ChronalVortexClass bitfield word")
    for name, _ in fields:
        if "(&raw mut (*this).%s).write" % name in text:
            raise SystemExit("patch_vortex_output: unexpected zero-write for %s" % name)

    def assign(m):
        field, rhs = m.group(1), m.group(2).strip()
        bit = bits[field]
        return ("(*this).VortexFlags = ((*this).VortexFlags & !%d_i32) | "
                "((((%s) as i32) & 1) << %d);" % (1 << bit, rhs, bit))

    text, n = re.subn(r"\(\*this\)\.(%s)\s*=\s*([^;]+);" % "|".join(n for n, _ in fields), assign, text)
    if n != 14:
        raise SystemExit("patch_vortex_output: vortex bitfield assignments %d != 14" % n)
    for name, bit in fields:
        text = re.sub(r"\(\*this\)\.%s\b" % name,
                      lambda m, b=bit: "((((*this).VortexFlags << %d) >> 31))" % (31 - b), text)
    if re.search(r"\.(%s)\b" % "|".join(n for n, _ in fields), text):
        raise SystemExit("patch_vortex_output: a widened vortex bitfield survived")
    return text


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten GraphicBufferClass over GraphicViewPortClass.
    vp = struct_fields(text, "GraphicViewPortClass")
    gb = struct_fields(text, "GraphicBufferClass")
    text = replace_n(text,
        "pub struct GraphicBufferClass {\n%s\n}" % gb,
        "pub struct GraphicBufferClass {\n%s\n%s\n}" % (vp, gb),
        1, "GraphicBufferClass flatten")

    # Flatten ObjectClass -> TechnoClass -> BuildingClass.
    obj = struct_fields(text, "ObjectClass")
    tech = struct_fields(text, "TechnoClass")
    bldg = struct_fields(text, "BuildingClass")
    text = replace_n(text,
        "pub struct TechnoClass {\n%s\n}" % tech,
        "pub struct TechnoClass {\n%s\n%s\n}" % (obj, tech),
        1, "TechnoClass flatten")
    text = replace_n(text,
        "pub struct BuildingClass {\n%s\n}" % bldg,
        "pub struct BuildingClass {\n%s\n%s\n%s\n}" % (obj, tech, bldg),
        1, "BuildingClass flatten")

    # Widen ChronalVortexClass fields (scoped to its struct).
    m = re.search(r"pub struct ChronalVortexClass \{.*?\n\}\n", text, re.S)
    if m is None:
        raise SystemExit("patch_vortex_output: ChronalVortexClass struct not found")
    body = m.group(0)
    widened, n = re.subn(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", body)
    if n != 25:
        raise SystemExit("patch_vortex_output: widened %d fields, want 25" % n)
    text = text[:m.start()] + widened + text[m.end():]

    text = replace_n(text,
        """                cnc_snprintf(
                    (*this).FileName.as_mut_ptr() as *mut c_char,
                    ::std::mem::size_of::<[c_char; 256]>() as usize,
                    c"%s".as_ptr() as *const c_char,
                    (filename),""",
        """                cnc_sprintf(
                    (*this).FileName.as_mut_ptr() as *mut c_char,
                    c"%s".as_ptr(),
                    Box::new([CrtArg::Str(filename)]),""",
        1, "snprintf %s site")

    text, n = re.subn(r"(Coordinate_Remap\(\s*this,\s*)(_inbuffer\b)",
                      r"\1(_inbuffer as *mut GraphicViewPortClass)", text)
    if n != 1:
        raise SystemExit("patch_vortex_output: Coordinate_Remap upcasts %d, want 1" % n)

    text = text.replace("HousesType_HOUSE_GOOD,\n                );\n                __p\n", "HousesType_HOUSE_GOOD,\n                );\n                __p as *mut TechnoClass\n", 1)
    text, n = re.subn(r"let _inbuffer: \*mut GraphicViewPortClass = \(\*this\)\.RenderBuffer;",
     "let _inbuffer: *mut GraphicViewPortClass = ((*this).RenderBuffer as *mut GraphicViewPortClass);", text)
    if n != 1:
        raise SystemExit("patch_vortex_output: _inbuffer cast %d, want 1" % n)
    text += "\npub fn register_static_destructor(_f: fn()) {}\n"

    text = text.replace("unsafe fn Hide(this: *mut Self)", "pub unsafe fn Hide(this: *mut Self)", 1)
    text = text.replace("unsafe fn Show(this: *mut Self)", "pub unsafe fn Show(this: *mut Self)", 1)

    text, n = re.subn(r"(?m)^\s*\*ChronalVortex_\d+_get\(\);", "    let _ = ChronalVortex_45_get();", text)
    if n != 1:
        raise SystemExit("patch_vortex_output: vortex touch %d, want 1" % n)

    text, n = re.subn(r"let mut oldpage: \*mut GraphicViewPortClass =\s*\(unsafe \{ Set_Logic_Page_30\(\(\*this\)\.RenderBuffer\) \}\);",
     "let mut oldpage: *mut GraphicViewPortClass =\n                    (unsafe { Set_Logic_Page_30((*this).RenderBuffer) } as *mut GraphicViewPortClass);", text)
    if n != 1:
        raise SystemExit("patch_vortex_output: oldpage cast %d, want 1" % n)

    text = pack_vortex_flags(text)
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
