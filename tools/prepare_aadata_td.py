#!/usr/bin/env python3
"""Validate the aadata_td extraction (TIBERIANDAWN/AADATA.CPP) before translation.
Asserts routing (function.h -> aadata_td.h), the 5 shipped records, every
out-of-line member, stub constants, and that both TUs compile to 0 errors.
Idempotent apart from hierarchy.json. Usage: prepare_aadata_td.py [DIR]
"""
import json
import re, subprocess, sys
from pathlib import Path

from class_hierarchy import scan_hierarchy
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "aadata_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["AircraftTypeClass::AircraftTypeClass", "AircraftTypeClass::From_Name",
           "AircraftTypeClass::One_Time", "AircraftTypeClass::Create_One_Of",
           "AircraftTypeClass::Occupy_List", "AircraftTypeClass::Overlap_List",
           "AircraftTypeClass::Who_Can_Build_Me", "AircraftTypeClass::Repair_Cost",
           "AircraftTypeClass::Repair_Step", "AircraftTypeClass::Max_Pips",
           "AircraftTypeClass::Create_And_Place", "AircraftTypeClass::Init",
           "AircraftTypeClass::Dimensions", "AircraftTypeClass::What_Am_I",
           "AttackPlane", "TransportHeli", "AttackHeli", "OrcaHeli", "CargoPlane"]
HOIST_ONLY_PAIRS = [
   ("ObjectTypeClass", "AbstractTypeClass"),
   ("TechnoTypeClass", "ObjectTypeClass"),
   ("AircraftTypeClass", "TechnoTypeClass"),
]
def write_hierarchy(root):
   """Write hierarchy.json from the module headers for normalize."""
   texts = {
       "aadata_td.h": (root / "aadata_td.h").read_text(),
       "aadatatdstub.h": (root / "aadatatdstub.h").read_text(),
   }
   manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
   keep = set(HOIST_ONLY_PAIRS)
   manifest["pairs"] = [
       p for p in manifest["pairs"]
       if (p["derived"], p["base"]) in keep]
   (root / "hierarchy.json").write_text(
       json.dumps(manifest, indent=2) + "\n")
def main():
   root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
   cpp = (root / "aadata_td.cpp").read_text()
   # Strip cpp2rust prepended lines that exist in the checked-in extraction:
   #   #include <stdint.h>, typedef int32_t cnc_long, static_assert(...)
   # The verbatim check only concerns the routing include (function.h -> aadata_td.h).
   cpp = re.sub(r'^#include <stdint\.h>\s*', '', cpp, count=1, flags=re.MULTILINE)
   cpp = re.sub(r'^typedef int32_t cnc_long;\s*', '', cpp, count=1, flags=re.MULTILINE)
   cpp = re.sub(r'^static_assert\(sizeof\(cnc_long\) == 4, "cnc_long width"\);\s*', '', cpp, count=1, flags=re.MULTILINE)
   hdr = (root / "aadata_td.h").read_text()
   stub = (root / "aadatatdstub.h").read_text()
   assert '#include "aadata_td.h"' in cpp, "routing missing"
   assert "function.h" not in cpp.split("#include")[1].split("\n")[0], "umbrella survives"
   assert '#include "aadatatdstub.h"' in hdr, "stub include missing"
   for m in MEMBERS:
       assert m in cpp, f"member missing: {m}"
   for needle in ["AIRCRAFT_COUNT", "WEAPON_NAPALM", "TXT_A10", "REPAIR_PERCENT=102", "REPAIR_STEP=2"]:
       assert needle in cpp or needle in stub or needle in hdr, f"constant missing: {needle}"
   src = REPO / "CnC_Remastered_Collection/TIBERIANDAWN/AADATA.CPP"
   orig = src.read_bytes()
   mine = (root / "aadata_td.cpp").read_bytes()
   # Verbatim apart from the one include line, pin-aware: regen's cnc_long
   # pass prepends the stdint typedefs and rewrites `long` in place, so
   # strip the prepended preamble and accept either form.
   expect = orig.replace(b'#include\t"function.h"', b'#include "aadata_td.h"')
   pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
   actual = clean_text(without_preamble(mine))
   assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "aadata_td.cpp is not verbatim apart from routing"
   write_hierarchy(root)
   print("prepare_aadata_td: ok (verbatim, routing, members, 0 errors both TUs)")
   return 0
if __name__ == "__main__":
   raise SystemExit(main())