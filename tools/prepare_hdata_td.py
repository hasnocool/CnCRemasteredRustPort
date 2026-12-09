#!/usr/bin/env python3
"""Normalise the ``hdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/HDATA.CPP`` is the Tiberian Dawn house-type table. Measured:
188 own live lines, class set ``['HouseTypeClass']``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, so the
extraction routes it at ``hdata.h`` and supplies the reached collaborators in
``hdatastub.h``:

* ``HousesType`` (``DEFINES.H:655-670``) -- ``HOUSE_NONE`` -1,
  ``HOUSE_GOOD``..``HOUSE_MULTI6`` 0..9, ``HOUSE_COUNT`` 10;
* ``PlayerColorType`` (``DEFINES.H:685-697``) -- ``REMAP_NONE`` -1,
  ``REMAP_GOLD``..``REMAP_BLUE`` 0..5;
* ``TXT_GDI`` 33, ``TXT_NOD`` 34, ``TXT_CIVILIAN`` 35, ``TXT_JP`` 36
  (``CONQUER.H:49-52``);
* the seven 256-byte remap tables (``CONST.CPP:294-427``), carried verbatim in
  ``hdatastub.cpp`` so the harness can compare the selected table exactly;
* ``stricmp``, the MSVC CRT case-insensitive compare ``From_Name`` calls.

``HouseTypeClass`` has no base class, so ``hdata.h`` carries ``TYPE.H:137-225``
verbatim and nothing is flattened.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` at ``hdata.h``;
2. asserts the routing, the closure names and the pinned values;
3. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
4. compiles and runs a probe over the pinned values: the two enumerations, the
   text ids, every one of the ten static house objects (name, full name,
   suffix, lemon, both colours, remap colour and table identity, voice prefix,
   the seven bias fields), ``From_Name`` and ``One_Time``.

Usage: prepare_hdata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "hdata_td"

PROBE = r"""
#include "hdata.h"
#include <cstdio>

static int Table_ID(unsigned char const *table)
{
	if (table == RemapGold) return 0;
	if (table == RemapRed) return 1;
	if (table == RemapBlue) return 2;
	if (table == RemapOrange) return 3;
	if (table == RemapGreen) return 4;
	if (table == RemapLtBlue) return 5;
	if (table == RemapNone) return 6;
	return -1;
}

int main()
{
	std::printf("enum %d %d %d %d %d %d\n",
		(int)HOUSE_NONE, (int)HOUSE_GOOD, (int)HOUSE_BAD, (int)HOUSE_JP,
		(int)HOUSE_MULTI6, (int)HOUSE_COUNT);
	std::printf("color %d %d %d %d %d %d\n",
		(int)REMAP_NONE, (int)REMAP_GOLD, (int)REMAP_LTBLUE,
		(int)REMAP_ORANGE, (int)REMAP_GREEN, (int)REMAP_BLUE);
	std::printf("txt %d %d %d %d\n", TXT_GDI, TXT_NOD, TXT_CIVILIAN, TXT_JP);

	for (int i = HOUSE_GOOD; i < HOUSE_COUNT; i++) {
		HouseTypeClass const &h = HouseTypeClass::As_Reference((HousesType)i);
		std::printf("h %d %s %d %s %u %u %u %d %d %c %d %d %d %d %d %d %d\n",
			(int)h.House, h.IniName, h.FullName, h.Suffix, h.Lemon,
			(unsigned)h.Color, (unsigned)h.BrightColor,
			(int)h.RemapColor, Table_ID(h.RemapTable), h.Prefix,
			(int)h.FirepowerBias, (int)h.GroundspeedBias,
			(int)h.AirspeedBias, (int)h.ArmorBias, (int)h.ROFBias,
			(int)h.CostBias, (int)h.BuildSpeedBias);
	}

	std::printf("from %d %d %d %d %d %d\n",
		(int)HouseTypeClass::From_Name("GoodGuy"),
		(int)HouseTypeClass::From_Name("badguy"),
		(int)HouseTypeClass::From_Name("MULTI6"),
		(int)HouseTypeClass::From_Name("Neutral"),
		(int)HouseTypeClass::From_Name("nope"),
		(int)HouseTypeClass::From_Name(0));

	HouseTypeClass::One_Time();
	HouseTypeClass const &jp = HouseTypeClass::As_Reference(HOUSE_JP);
	std::printf("special %u %u\n", (unsigned)jp.Color, (unsigned)jp.BrightColor);
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H:655-670` and `:685-697`, verbatim.
    "enum -1 0 1 3 9 10",
    "color -1 0 1 4 3 5",
    "txt 33 34 35 36",
    # The ten shipped statics (`HDATA.CPP:48-224`), in `HOUSE_GOOD`..`MULTI6`
    # order: house, INI name, full name, suffix, lemon, colour, bright colour,
    # remap colour, remap table identity (0 Gold, 1 Red, 2 Blue, 3 Orange,
    # 4 Green, 5 LtBlue, 6 None), voice prefix, then the seven 1.0 biases.
    "h 0 GoodGuy 33 GDI 0 180 176 0 0 G 1 1 1 1 1 1 1",
    "h 1 BadGuy 34 NOD 0 123 127 1 5 B 1 1 1 1 1 1 1",
    "h 2 Neutral 35 CIV 0 205 202 0 6 C 1 1 1 1 1 1 1",
    "h 3 Special 36 JP 0 205 202 0 6 J 1 1 1 1 1 1 1",
    "h 4 Multi1 35 MP1 0 205 202 1 5 M 1 1 1 1 1 1 1",
    "h 5 Multi2 35 MP2 0 205 202 4 3 M 1 1 1 1 1 1 1",
    "h 6 Multi3 35 MP3 0 205 202 3 4 M 1 1 1 1 1 1 1",
    "h 7 Multi4 35 MP4 0 205 202 5 2 M 1 1 1 1 1 1 1",
    "h 8 Multi5 35 MP5 0 205 202 0 0 M 1 1 1 1 1 1 1",
    "h 9 Multi6 35 MP6 0 205 202 2 1 M 1 1 1 1 1 1 1",
    # `From_Name` is case-insensitive; an unknown or null name is HOUSE_NONE.
    "from 0 1 9 2 -1 -1",
    # `One_Time` casts the special house's colours to COLOR_BAD 123 /
    # COLOR_BRIGHT_BAD 127 (`HDATA.CPP:284-292`).
    "special 123 127",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

CLOSURE = (
    "HousesType", "PlayerColorType", "HouseTypeClass", "Pointers",
    "From_Name", "As_Reference", "One_Time", "stricmp",
    "RemapGold", "RemapRed", "RemapBlue", "RemapOrange", "RemapGreen",
    "RemapLtBlue", "RemapNone", "TXT_GDI", "TXT_NOD", "TXT_CIVILIAN",
    "TXT_JP", "HOUSE_COUNT", "HOUSE_FIRST",
)

FORBIDDEN = ("function.h", "HouseClass", "WeaponTypeClass",
             "WarheadTypeClass", "BuildingTypeClass", "AbstractTypeClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_hdata_td: " + message)


def route(root: Path) -> bool:
    source = root / "hdata.cpp"
    text = source.read_text()
    new = text.replace('#include\t"function.h"', '#include "hdata.h"', 1)
    if new == text:
        new = text.replace('#include "function.h"', '#include "hdata.h"', 1)
    if new == text and '#include "hdata.h"' not in text:
        fail("the module no longer includes function.h at the expected spelling")

    # The vendor loop increments a `HousesType`, which MSVC accepted and
    # clang rejects. The extraction spells the increment the way the sibling
    # `warhead` extraction does, preserving the shipped successor value.
    loop_old = "for (HousesType house = HOUSE_FIRST; house < HOUSE_COUNT; house++) {"
    loop_new = ("for (HousesType house = HOUSE_FIRST; house < HOUSE_COUNT; "
                "house = (HousesType)(house + 1)) {")
    if loop_old in new:
        new = new.replace(loop_old, loop_new, 1)
    elif loop_new not in new:
        fail("the shipped From_Name loop is missing at the expected spelling")

    if new != text:
        source.write_text(new)
        return True
    return False


def assert_text(root: Path) -> None:
    cpp = (root / "hdata.cpp").read_text()
    header = (root / "hdata.h").read_text()
    stub = (root / "hdatastub.h").read_text()
    stub_cpp = (root / "hdatastub.cpp").read_text()

    if cpp.count('#include "hdata.h"') != 1:
        fail("hdata.cpp does not route function.h at hdata.h")
    if "function.h" in cpp:
        fail("hdata.cpp still includes function.h")

    if '#ifndef HOUSE_H\n#define HOUSE_H\n\n#include "hdatastub.h"' not in header:
        fail("hdata.h does not include the stub after its guard")
    for member in ("class HouseTypeClass {",
                   "HousesType House;", "char const *IniName;",
                   "int FullName;", "char Suffix[4];", "unsigned Lemon;",
                   "unsigned char Color;", "unsigned char BrightColor;",
                   "unsigned char const * RemapTable;",
                   "PlayerColorType RemapColor;", "char Prefix;",
                   "float FirepowerBias;", "float GroundspeedBias;",
                   "float AirspeedBias;", "float ArmorBias;",
                   "float ROFBias;", "float CostBias;",
                   "float BuildSpeedBias;",
                   "static HousesType  From_Name(char const *name);",
                   "static HouseTypeClass const &  As_Reference(HousesType house);",
                   "static void One_Time(void);",
                   "static HouseTypeClass const * const Pointers[HOUSE_COUNT];"):
        if member not in header:
            fail("hdata.h is missing `%s`" % member)
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    for name in FORBIDDEN:
        if name in code_lines:
            fail("hdata.h carries the foreign name %s" % name)

    for name in CLOSURE:
        if name not in stub:
            fail("the stub is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)
    for needle in ("HOUSE_NONE=-1", "HOUSE_COUNT", "HOUSE_FIRST=HOUSE_GOOD",
                   "REMAP_NONE = -1", "REMAP_FIRST=REMAP_GOLD",
                   "#define TXT_GDI", "#define TXT_JP",
                   "unsigned char const RemapGold[256];"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for name in ("RemapGold", "RemapRed", "RemapBlue", "RemapOrange",
                 "RemapGreen", "RemapLtBlue", "RemapNone"):
        if "unsigned char const %s[256] =" % name not in stub_cpp:
            fail("the stub TU is missing the shipped %s table" % name)
    if "int stricmp(char const *a, char const *b)" not in stub_cpp:
        fail("the stub TU is missing the stricmp definition")


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(repo / "cpp" / "win32shim"),
                           "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        fail("%s does not compile to 0 errors: %s"
             % (name, result.stderr.strip()))


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + ["-I", str(root), str(source),
                                 str(root / "hdata.cpp"),
                                 str(root / "hdatastub.cpp"),
                                 "-o", str(binary)]
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 0:
            fail("the probe does not compile:\n" + result.stderr)
        run = subprocess.run([str(binary)], capture_output=True, text=True)
        if run.returncode != 0:
            fail("the probe exited %d" % run.returncode)
        lines = tuple(run.stdout.splitlines())
        if lines != EXPECTED:
            fail("the probe values are %r, expected %r" % (lines, EXPECTED))


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_hdata_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    assert_text(root)
    compile_one(root, "hdata.cpp")
    compile_one(root, "hdatastub.cpp")
    probe(root)

    print("prepare_hdata_td: umbrella routed at hdata.h; 0 errors, 2 TUs, "
          "%d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
