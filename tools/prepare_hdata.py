#!/usr/bin/env python3
"""Normalise the ``hdata`` extraction for cpp2rust and pin its closure.

``REDALERT/HDATA.CPP`` is the Red Alert house-type table. Measured: 271 own
live lines, class set ``['AbstractTypeClass', 'CCINIClass', 'HouseTypeClass']``.
The unit includes ``function.h``, the umbrella that pulls in the whole object
model, so the extraction routes it at ``hdata.h`` and supplies the reached
collaborators in ``hdatastub.h``:

* ``AbstractTypeClass`` (``TYPE.H:50-107``) with the shipped constructor body
  (``ABSTRACT.CPP:131-138``);
* ``HouseTypeClass`` (``TYPE.H:102-179``), byte for byte apart from the
  dropped ``virtual`` and the unused ``NoInitClass`` constructor;
* ``HousesType`` (``DEFINES.H:655-680``), ``PlayerColorType``
  (``DEFINES.H:1227-1242``), ``RTTIType`` up to ``RTTI_HOUSETYPE``,
  ``fixed``, the twelve text ids and ``_MAX_EXT`` 256;
* ``ColorRemaps``/``RemapControlType`` (``DEFINES.H:3498-3512``), the
  ``TFixedIHeapClass<HouseTypeClass>`` surface (``HEAP.H:171-190``),
  ``CCINIClass`` (``CCINI.H:49``: ``Is_Present`` and ``Get_Fixed``) and
  ``stricmp``.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` at ``hdata.h``;
2. rewrites the ``From_Name`` enum increment to the cast clang accepts;
3. asserts the routing, the 20 shipped statics and the closure names;
4. compiles both translation units to **0 errors**;
5. compiles and runs a probe over the layouts, the enumerations, all twenty
   house objects, the remap-table identity, ``From_Name`` and ``Read_INI``.

Usage: prepare_hdata.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "hdata"

# The twenty shipped static house objects (`HDATA.CPP:48-240`).
STATICS = (
    "HouseEngland", "HouseGermany", "HouseFrance", "HouseUkraine", "HouseUSSR",
    "HouseGreece", "HouseTurkey", "HouseSpain", "HouseGood", "HouseBad",
    "HouseCivilian", "HouseJP", "HouseMulti1", "HouseMulti2", "HouseMulti3",
    "HouseMulti4", "HouseMulti5", "HouseMulti6", "HouseMulti7", "HouseMulti8",
)

# The shipped member functions the unit defines.
MEMBERS = (
    "HouseTypeClass::HouseTypeClass",
    "HouseTypeClass::operator new",
    "HouseTypeClass::operator delete",
    "HouseTypeClass::Init_Heap",
    "HouseTypeClass::From_Name",
    "HouseTypeClass::One_Time",
    "HouseTypeClass::As_Reference",
    "HouseTypeClass::Remap_Table",
    "HouseTypeClass::Read_INI",
)

CLOSURE_STUB = (
    "AbstractTypeClass", "HouseTypeClass", "RTTIType", "RTTI_HOUSETYPE",
    "HousesType", "HOUSE_SPAIN", "HOUSE_MULTI8", "HOUSE_COUNT",
    "PlayerColorType", "PCOLOR_COUNT", "PCOLOR_GOLD", "PCOLOR_BROWN",
    "TXT_CIVILIAN", "TXT_JP", "TXT_ENGLAND", "TXT_GOODGUY", "TXT_BADGUY",
    "fixed", "_MAX_EXT", "RemapControlType", "ColorRemaps",
    "TFixedIHeapClass", "HouseTypes", "CCINIClass", "Is_Present",
    "Get_Fixed", "stricmp",
)

PROBE = r"""
#include "hdata.h"
#include <cstdio>
#include <cstddef>
int main()
{
	printf("sz %d %d %d %d %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(HouseTypeClass), (int)offsetof(AbstractTypeClass, ID),
		(int)offsetof(AbstractTypeClass, IniName),
		(int)offsetof(HouseTypeClass, House),
		(int)offsetof(HouseTypeClass, Suffix),
		(int)offsetof(HouseTypeClass, RemapColor),
		(int)offsetof(HouseTypeClass, FirepowerBias));
	printf("enum %d %d %d %d %d\n", (int)HOUSE_COUNT, (int)PCOLOR_COUNT,
		(int)RTTI_HOUSETYPE, (int)HOUSE_SPAIN, (int)HOUSE_MULTI8);

	HouseTypeClass::Init_Heap();
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HouseTypeClass const & h = HouseTypeClass::As_Reference((HousesType)i);
		printf("h %d %d %s %d %s %u %d %d %d %d %d %d %d %d %d\n",
			i, (int)h.House, h.IniName, h.FullName, h.Suffix, h.Lemon,
			(int)h.RemapColor, (int)h.Prefix,
			(int)h.FirepowerBias, (int)h.GroundspeedBias,
			(int)h.AirspeedBias, (int)h.ArmorBias, (int)h.ROFBias,
			(int)h.CostBias, (int)h.BuildSpeedBias);
	}
	for (int i = 0; i < HOUSE_COUNT; i++) {
		HouseTypeClass const & h = HouseTypeClass::As_Reference((HousesType)i);
		printf("rt %d %d %d %d\n", i,
			h.Remap_Table() == ColorRemaps[h.RemapColor].RemapTable,
			(int)h.Remap_Table()[0], (int)h.Remap_Table()[1]);
	}
	printf("from %d %d %d %d %d %d %d %d %d %d\n",
		(int)HouseTypeClass::From_Name("England"),
		(int)HouseTypeClass::From_Name("germany"),
		(int)HouseTypeClass::From_Name("USSR"),
		(int)HouseTypeClass::From_Name("GoodGuy"),
		(int)HouseTypeClass::From_Name("BadGuy"),
		(int)HouseTypeClass::From_Name("Neutral"),
		(int)HouseTypeClass::From_Name("Special"),
		(int)HouseTypeClass::From_Name("Multi8"),
		(int)HouseTypeClass::From_Name("nope"),
		(int)HouseTypeClass::From_Name(0));

	HouseTypeClass copy = HouseTypeClass::As_Reference(HOUSE_GOOD);
	CCINIClass ini;
	ini.Put_Fixed("GoodGuy", "Firepower", 0x00018000);
	ini.Put_Fixed("GoodGuy", "Groundspeed", 0x00020000);
	ini.Put_Fixed("GoodGuy", "Airspeed", 0x00008000);
	ini.Put_Fixed("GoodGuy", "Armor", 0x00010000);
	ini.Put_Fixed("GoodGuy", "ROF", 0x0000C000);
	ini.Put_Fixed("GoodGuy", "Cost", 0x00014000);
	ini.Put_Fixed("GoodGuy", "BuildTime", 0x00004000);
	bool read = copy.Read_INI(ini);
	printf("ini %d %d %d %d %d %d %d %d\n", read,
		(int)copy.FirepowerBias, (int)copy.GroundspeedBias,
		(int)copy.AirspeedBias, (int)copy.ArmorBias, (int)copy.ROFBias,
		(int)copy.CostBias, (int)copy.BuildSpeedBias);
	CCINIClass none;
	bool absent = copy.Read_INI(none);
	printf("none %d %d %d %d\n", absent, ini.Is_Present("GoodGuy"),
		ini.Is_Present("BadGuy"), ini.Is_Present("GoodGuy", "Firepower"));
	return 0;
}
"""

EXPECTED = (
    # TYPE.H:50-107 + :102-179 with _MAX_EXT 256.
    "sz 36 332 4 8 36 37 300 304",
    "enum 20 11 12 0 19",
    # `HDATA.CPP:48-240`, in HOUSE_SPAIN..MULTI8 order: house, INI name, text
    # id, suffix, lemon, remap colour, voice prefix, then seven 1.0 biases.
    "h 0 0 Spain 371 SPN 0 0 83 1 1 1 1 1 1 1",
    "h 1 1 Greece 374 GRE 0 1 71 1 1 1 1 1 1 1",
    "h 2 2 USSR 372 RED 0 2 85 1 1 1 1 1 1 1",
    "h 3 3 England 369 ENG 0 3 69 1 1 1 1 1 1 1",
    "h 4 4 Ukraine 373 UKA 0 4 75 1 1 1 1 1 1 1",
    "h 5 5 Germany 370 GER 0 6 71 1 1 1 1 1 1 1",
    "h 6 6 France 375 FRA 0 5 70 1 1 1 1 1 1 1",
    "h 7 7 Turkey 376 TRK 0 7 84 1 1 1 1 1 1 1",
    "h 8 8 GoodGuy 458 GDI 0 1 71 1 1 1 1 1 1 1",
    "h 9 9 BadGuy 459 NOD 0 2 66 1 1 1 1 1 1 1",
    "h 10 10 Neutral 21 CIV 0 0 67 1 1 1 1 1 1 1",
    "h 11 11 Special 22 JP 0 0 74 1 1 1 1 1 1 1",
    "h 12 12 Multi1 21 MP1 0 0 77 1 1 1 1 1 1 1",
    "h 13 13 Multi2 21 MP2 0 1 77 1 1 1 1 1 1 1",
    "h 14 14 Multi3 21 MP3 0 2 77 1 1 1 1 1 1 1",
    "h 15 15 Multi4 21 MP4 0 3 77 1 1 1 1 1 1 1",
    "h 16 16 Multi5 21 MP5 0 4 77 1 1 1 1 1 1 1",
    "h 17 17 Multi6 21 MP6 0 6 77 1 1 1 1 1 1 1",
    "h 18 18 Multi7 21 MP7 0 5 77 1 1 1 1 1 1 1",
    "h 19 19 Multi8 21 MP8 0 7 77 1 1 1 1 1 1 1",
    # Every object stores the ColorRemaps[RemapColor] address, and the stub's
    # eleven tables are distinct (first byte colour+1).
    "rt 0 1 1 0",
    "rt 1 1 2 0",
    "rt 2 1 3 0",
    "rt 3 1 4 0",
    "rt 4 1 5 0",
    "rt 5 1 7 0",
    "rt 6 1 6 0",
    "rt 7 1 8 0",
    "rt 8 1 2 0",
    "rt 9 1 3 0",
    "rt 10 1 1 0",
    "rt 11 1 1 0",
    "rt 12 1 1 0",
    "rt 13 1 2 0",
    "rt 14 1 3 0",
    "rt 15 1 4 0",
    "rt 16 1 5 0",
    "rt 17 1 7 0",
    "rt 18 1 6 0",
    "rt 19 1 8 0",
    # `From_Name` is case-insensitive; unknown or null is HOUSE_NONE.
    "from 3 5 2 8 9 10 11 19 -1 -1",
    # `Read_INI` replaces every bias when the section is present.
    "ini 1 98304 131072 32768 65536 49152 81920 16384",
    "none 0 1 0 1",
)


def compile_errors(root: Path, source: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / source), "-o", str(root / (source + ".o"))],
        capture_output=True, text=True, errors="replace", timeout=120, cwd=root)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def run_probe(root: Path) -> list:
    probe = root / "_prepare_probe.cpp"
    binary = root / "_prepare_probe"
    probe.write_text(PROBE)
    try:
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root), str(probe),
             str(root / "hdata.cpp"), str(root / "hdatastub.cpp"),
             "-o", str(binary)],
            capture_output=True, text=True, timeout=180, cwd=root)
        if build.returncode != 0:
            sys.stderr.write(build.stderr)
            raise SystemExit("prepare_hdata: the probe does not compile")
        out = subprocess.run([str(binary)], capture_output=True, text=True,
                             timeout=120, cwd=root)
        if out.returncode != 0:
            raise SystemExit("prepare_hdata: the probe does not run")
        return out.stdout.splitlines()
    finally:
        probe.unlink(missing_ok=True)
        binary.unlink(missing_ok=True)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    source_path = root / "hdata.cpp"
    source = source_path.read_text()
    stub = (root / "hdatastub.h").read_text()
    header = (root / "hdata.h").read_text()

    if re.search(r'#\s*include\s+"function\.h"', source):
        raise SystemExit("prepare_hdata: function.h still included")
    if not re.search(r'#\s*include\s+"hdata\.h"', source):
        raise SystemExit("prepare_hdata: the include is not routed at hdata.h")
    if '#include "hdatastub.h"' not in header:
        raise SystemExit("prepare_hdata: hdata.h does not carry hdatastub.h")

    # clang rejects the MSVC `house++` on an enum; the cast is equivalent.
    enum_loop = ("\t\tfor (HousesType house = HOUSE_FIRST; house < HOUSE_COUNT; "
                 "house = (HousesType)(house + 1)) {")
    if enum_loop not in source:
        source = source.replace(
            "\t\tfor (HousesType house = HOUSE_FIRST; house < HOUSE_COUNT; house++) {",
            enum_loop)
        source_path.write_text(source)
    source = source_path.read_text()
    if "house < HOUSE_COUNT; house++)" in source:
        raise SystemExit("prepare_hdata: the From_Name increment survived")

    files = sorted(p.name for p in root.iterdir()
                   if p.suffix in (".cpp", ".h") and not p.name.endswith(".raw.rs"))
    expected = ["hdata.cpp", "hdata.h", "hdatastub.cpp", "hdatastub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_hdata: the extraction is %r, expected %r" % (files, expected))

    errors = compile_errors(root, "hdata.cpp") + compile_errors(root, "hdatastub.cpp")
    for leftover in ("hdata.cpp.o", "hdatastub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors:
        raise SystemExit(
            "prepare_hdata: the extraction has %d compile errors" % errors)

    for name in STATICS:
        if not re.search(r"static\s+HouseTypeClass\s+const\s+%s\s*\(" % name, source):
            raise SystemExit("prepare_hdata: the static `%s` is missing" % name)
    for name in MEMBERS:
        if name not in source:
            raise SystemExit("prepare_hdata: the member `%s` is missing" % name)
    for name in CLOSURE_STUB:
        if not re.search(r"\b%s\b" % re.escape(name), stub + header):
            raise SystemExit("prepare_hdata: the closure omits `%s`" % name)

    actual = [line.strip() for line in run_probe(root)]
    if actual != list(EXPECTED):
        for got, want in zip(actual, EXPECTED):
            if got != want:
                raise SystemExit(
                    "prepare_hdata: pinned value mismatch\n  got  %r\n  want %r"
                    % (got, want))
        raise SystemExit(
            "prepare_hdata: the probe printed %d lines, expected %d"
            % (len(actual), len(EXPECTED)))

    print("prepare_hdata: %d statics, %d members, 0 compile errors, %d pinned "
          "readings" % (len(STATICS), len(MEMBERS), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
