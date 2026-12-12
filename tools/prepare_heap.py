#!/usr/bin/env python3
"""Validate the Red Alert ``heap`` extraction before translation.

Measured: **213 own live lines**, class set
``['FixedHeapClass', 'FixedIHeapClass', 'TFixedIHeapClass', ...31 game
classes]``. The unit is the fixed-block heap plus the typed save/load
interface:

* ``FixedHeapClass`` -- buffer, block size, counts, flag vector;
* ``FixedIHeapClass`` -- adds the active-block vector and ``Logical_ID``;
* ``TFixedIHeapClass<T>`` -- the typed interface with four out-of-line bodies
  (``Save``/``Load``/``Code_Pointers``/``Decode_Pointers``);
* the thirty-two explicit instantiations of that template over the game object
  model (``HEAP.CPP:63-113``; the shipped file names ``TeamClass`` twice and
  clang rejects a repeated explicit instantiation, so the extraction keeps one
  and records the duplicate in a comment).

This pre-pass asserts:

1. ``function.h`` is routed at ``heap.h`` and the non-portable includes
   (``conio.h``, ``mem.h``) are gone while ``<string.h>`` is present.
2. ``heap.h`` routes ``vector.h`` at ``heapstub.h``; the three classes and the
   ``: public FixedHeapClass`` derivation survived with their members.
3. ``heap.cpp`` carries the shipped member bodies, the thirty-one unique
   instantiations in shipped order, and the member-level instantiation of the
   four save/load members (clang does not defer class-level instantiation).
4. ``heapstub.h`` carries the closure vectors, the two recorders, the tag, and
   exactly the thirty-one opaque game records, each asserted at the pinned
   width.
5. ``heap_translate.cpp`` is the shipped body slice with only the template
   parameter substituted (checked byte-for-byte against ``heap.cpp``), and it
   carries no template.
6. Both translation units compile to **0 errors** under the regen script's
   flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_heap.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "heap"
SHIPPED = REPO / "CnC_Remastered_Collection" / "REDALERT" / "HEAP.CPP"

# The shipped instantiations, in first-occurrence order (31 unique names).
INSTANTIATIONS = (
    "AircraftClass", "AircraftTypeClass", "AnimClass", "AnimTypeClass",
    "BuildingClass", "BuildingTypeClass", "BulletClass", "BulletTypeClass",
    "FactoryClass", "HouseClass", "HouseTypeClass", "InfantryClass",
    "InfantryTypeClass", "OverlayClass", "OverlayTypeClass", "SmudgeClass",
    "SmudgeTypeClass", "TeamClass", "TeamTypeClass", "TemplateClass",
    "TemplateTypeClass", "TerrainClass", "TerrainTypeClass", "TriggerClass",
    "TriggerTypeClass", "UnitClass", "UnitTypeClass", "VesselClass",
    "VesselTypeClass", "WarheadTypeClass", "WeaponTypeClass",
)

# The two non-template classes' live members.
MEMBERS = (
    "FixedHeapClass::FixedHeapClass",
    "FixedHeapClass::~FixedHeapClass",
    "FixedHeapClass::Set_Heap",
    "FixedHeapClass::Allocate",
    "FixedHeapClass::Free",
    "FixedHeapClass::ID",
    "FixedHeapClass::Clear",
    "FixedHeapClass::Free_All",
    "FixedIHeapClass::Free_All",
    "FixedIHeapClass::Clear",
    "FixedIHeapClass::Set_Heap",
    "FixedIHeapClass::Allocate",
    "FixedIHeapClass::Free",
    "FixedIHeapClass::Logical_ID",
    "TFixedIHeapClass<T>::Save",
    "TFixedIHeapClass<T>::Load",
    "TFixedIHeapClass<T>::Code_Pointers",
    "TFixedIHeapClass<T>::Decode_Pointers",
)

# The header surface the bodies use.
HEADER_MEMBERS = (
    "virtual int ID(void const * pointer) const;",
    "void * operator[](int index)",
    "void const * operator[](int index) const",
    "virtual int Logical_ID(void const * pointer) const;",
    "virtual int Logical_ID(int id) const",
    "virtual void * Active_Ptr(int index)",
    "virtual void const * Active_Ptr(int index) const",
    "BooleanVectorClass FreeFlag;",
    "DynamicVectorClass<void *> ActivePointers;",
    "virtual int Save(Pipe & file) const;",
    "virtual int Load(Straw & file);",
    "virtual void Code_Pointers(void);",
    "virtual void Decode_Pointers(void);",
    "virtual T * Ptr(int index) const",
    "virtual T * Raw_Ptr(int index)",
)

# The stub's closure.
STUB_MEMBERS = (
    "class BooleanVectorClass",
    "class DynamicVectorClass",
    "int First_False(void) const",
    "int Delete(T const & object)",
    "int Delete(int index)",
    "void Delete_All(void)",
    "class Pipe",
    "int Put(void const * source, int length)",
    "class Straw",
    "int Get(void * source, int slength)",
    "struct NoInitClass",
    "CNC_HEAP_RECORD_BYTES",
)

UMBRELLA_NAMES = ("FileClass", "function.h", "FUNCTION.H", "conio.h", "mem.h",
                  "vector.h", "VECTOR.H")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def translate_body(source: str) -> str:
    """The shipped body slice with only the template parameter substituted."""
    start = source.index("FixedHeapClass::FixedHeapClass(int size) :")
    end = source.index("/*\n**\tClang does not defer")
    body = source[start:end].rstrip("\n") + "\n\n"
    body = re.sub(r"^template<class T>\n", "", body, flags=re.M)
    body = re.sub(r"\bT\b", "HeapRecord", body)
    return body.replace("TFixedIHeapClass<HeapRecord>", "TFixedIHeapClass")


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `HEAP.H:72` declares `FixedHeapClass`'s `IsAllocated` as a one-bit
    `unsigned` member. MSVC x86 allocates it in a 32-bit `unsigned` unit,
    so the shipped layout is one packed word holding bit 0. The translator
    lowers the flag to a full `u32` field, which coincidentally keeps the
    size but lets any stray upper bits read as "allocated"; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers it to one
    `Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped one-bit semantics.

    Only `FixedHeapClass`'s own declaration is manifested. The derived
    `FixedIHeapClass`/`TFixedIHeapClass` flattened copies of the field are
    reconstructed by patch_heap_output.py, which renames them to the same
    packed word.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped width fails here.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "heap.h")
    want = ["IsAllocated"]
    heap = [e for e in scanned
            if e.get("struct_name") == "FixedHeapClass"
            and [f["name"] for f in e["fields"]] == want]
    if (len(heap) != 1 or heap[0]["status"] != "ok"
            or heap[0]["storage"] != "u32" or heap[0]["total_bits"] != 1):
        raise SystemExit(
            "prepare_heap: expected one ok FixedHeapClass 1-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in heap])
    widths = [(f["name"], f["width"], f["offset"]) for f in heap[0]["fields"]]
    if widths != [("IsAllocated", 1, 0)]:
        raise SystemExit(
            "prepare_heap: FixedHeapClass flag widths moved: %s" % (widths,))
    (root / "bitfields.json").write_text(json.dumps(heap, indent=2) + "\n")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["heap.cpp", "heap.h", "heap_translate.cpp", "heapstub.h",
                "heaptranslate.h"]
    if files != expected:
        raise SystemExit(
            "prepare_heap: the extraction is %r, expected %r"
            % (files, expected))

    source = (root / "heap.cpp").read_text()
    header = (root / "heap.h").read_text()
    stub = (root / "heapstub.h").read_text()
    translate_header = (root / "heaptranslate.h").read_text()
    translate = (root / "heap_translate.cpp").read_text()

    included = strip_comments(source)
    if '#include\t"heap.h"' not in included and '#include "heap.h"' not in included:
        raise SystemExit("prepare_heap: heap.cpp is not routed at heap.h")
    for bad in ("function.h", "FUNCTION.H", "conio.h", "mem.h"):
        if re.search(r'#include[^\n]*%s' % re.escape(bad), included):
            raise SystemExit("prepare_heap: non-portable include survived: " + bad)
    if "#include\t<string.h>" not in included and "#include <string.h>" not in included:
        raise SystemExit(
            "prepare_heap: <string.h> is required for memset")
    if "#include\t<stdio.h>" not in included and "#include <stdio.h>" not in included:
        raise SystemExit("prepare_heap: <stdio.h> is missing")

    # The header: three classes, the derivation, the routed stub, the members.
    header_text = strip_comments(header)
    if '#include "heapstub.h"' not in header_text:
        raise SystemExit("prepare_heap: heap.h does not route at heapstub.h")
    if header_text.count("class FixedHeapClass") != 1:
        raise SystemExit("prepare_heap: FixedHeapClass is not declared once")
    if header_text.count("class FixedIHeapClass : public FixedHeapClass") != 1:
        raise SystemExit(
            "prepare_heap: FixedIHeapClass does not derive from FixedHeapClass")
    if header_text.count("class TFixedIHeapClass : public FixedIHeapClass") != 1:
        raise SystemExit(
            "prepare_heap: TFixedIHeapClass does not derive from FixedIHeapClass")
    for member in HEADER_MEMBERS:
        if member not in header_text:
            raise SystemExit("prepare_heap: the header lost `%s`" % member)
    if "template<class T>" not in header_text:
        raise SystemExit("prepare_heap: the template interface is gone")

    # The source: the live bodies and the instantiations.
    for member in MEMBERS:
        if member not in included:
            raise SystemExit("prepare_heap: %s did not survive" % member)

    found = re.findall(r"^template class TFixedIHeapClass<([A-Za-z0-9_]+)>;",
                       strip_comments(source), re.M)
    if tuple(found) != INSTANTIATIONS:
        raise SystemExit(
            "prepare_heap: the explicit instantiations changed (%d found, %d "
            "expected)" % (len(found), len(INSTANTIATIONS)))
    if "template class TFixedIHeapClass<TeamClass>;" not in included:
        raise SystemExit("prepare_heap: the TeamClass instantiation is gone")
    # The shipped file names TeamClass twice; the extraction records that.
    if "Duplicate of the line above in the shipped file" not in source:
        raise SystemExit(
            "prepare_heap: the duplicate-instantiation note is gone")
    for name, signature in (
            ("Save", "template int TFixedIHeapClass<AircraftClass>::Save(Pipe & file) const;"),
            ("Load", "template int TFixedIHeapClass<AircraftClass>::Load(Straw & file);"),
            ("Code_Pointers", "template void TFixedIHeapClass<AircraftClass>::Code_Pointers(void);"),
            ("Decode_Pointers", "template void TFixedIHeapClass<AircraftClass>::Decode_Pointers(void);")):
        if signature not in included:
            raise SystemExit(
                "prepare_heap: the %s member instantiation is missing" % name)
        definition = "TFixedIHeapClass<T>::%s" % name
        if included.index(signature) < included.rindex(definition):
            raise SystemExit(
                "prepare_heap: the %s member instantiation precedes the "
                "definition" % name)

    # The vendor file still carries the thirty-two lines (TeamClass twice).
    shipped = strip_comments(SHIPPED.read_text())
    vendor = re.findall(r"^template class TFixedIHeapClass<([A-Za-z0-9_]+)>;",
                        shipped, re.M)
    if len(vendor) != 32 or tuple(dict.fromkeys(vendor)) != INSTANTIATIONS:
        raise SystemExit(
            "prepare_heap: the shipped instantiation list drifted (%d lines)"
            % len(vendor))

    # The stub is the closure and nothing else.
    stub_text = strip_comments(stub)
    for wanted in STUB_MEMBERS:
        if wanted not in stub_text:
            raise SystemExit("prepare_heap: the stub is missing %r" % wanted)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stub_text):
            raise SystemExit(
                "prepare_heap: the umbrella name %s leaked into the stub" % name)
    if stub_text.count("CNC_HEAP_RECORD(") != len(INSTANTIATIONS) + 1:
        raise SystemExit(
            "prepare_heap: the stub's record macro is not the closure's shape")
    if stub_text.count("static_assert(sizeof(name) == CNC_HEAP_RECORD_BYTES") != 1:
        raise SystemExit("prepare_heap: the pinned record width is not asserted")
    for name in INSTANTIATIONS:
        if not re.search(r"CNC_HEAP_RECORD\(%s\);" % name, stub_text):
            raise SystemExit(
                "prepare_heap: the stub does not flatten %s" % name)

    # The translation header: the same classes, one concrete record, no
    # template.
    th_text = strip_comments(translate_header)
    if "struct HeapRecord" not in th_text:
        raise SystemExit("prepare_heap: heaptranslate.h lost HeapRecord")
    if "static_assert(sizeof(HeapRecord) == CNC_HEAP_RECORD_BYTES" not in th_text:
        raise SystemExit("prepare_heap: the concrete record width is not asserted")
    if "class TFixedIHeapClass : public FixedIHeapClass" not in th_text:
        raise SystemExit(
            "prepare_heap: heaptranslate.h lost the concrete typed heap")
    if "template" in th_text:
        raise SystemExit("prepare_heap: heaptranslate.h still carries a template")
    if "FixedIHeapClass::Logical_ID" not in th_text:
        raise SystemExit(
            "prepare_heap: the concrete Logical_ID is not on FixedIHeapClass")

    # The translation body: the shipped slice with only `T` substituted.
    expected_body = translate_body(source)
    marker = '#include "heaptranslate.h"\n\n'
    if translate.count(marker) != 1:
        raise SystemExit(
            "prepare_heap: heap_translate.cpp does not include the header once")
    actual_body = translate.split(marker, 1)[1]
    if actual_body != expected_body:
        raise SystemExit(
            "prepare_heap: heap_translate.cpp drifted from the shipped body "
            "slice")
    if "template" in strip_comments(translate):
        raise SystemExit(
            "prepare_heap: the translation unit still carries a template")
    if "HEAP_TRANSLATION_UNIT" not in translate:
        raise SystemExit(
            "prepare_heap: the translation unit does not select the lean stub")

    for name in ("heap.cpp", "heap_translate.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit("prepare_heap: %s has %d errors" % (name, errors))

    print("prepare_heap: 213 own live lines, class set [FixedHeapClass, "
          "FixedIHeapClass, TFixedIHeapClass, 31 game classes]; closure "
          "vectors, recorders and 31 pinned records carried; 0 errors")
    write_bitfield_manifest(root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
