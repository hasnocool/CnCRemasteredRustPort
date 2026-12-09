#!/usr/bin/env python3
"""Normalise the ``warhead`` extraction for cpp2rust and pin its closure.

``REDALERT/WARHEAD.CPP`` is the Red Alert warhead-type table. Measured: 53 own
live lines, class set ``['CCINIClass', 'TFixedIHeapClass', 'WarheadTypeClass']``.
The unit includes ``function.h``, the umbrella that pulls in the whole object
model, so the extraction routes it at ``warhead.h`` and supplies the reached
collaborators in ``warheadstub.h``:

* ``ArmorType`` / ``WarheadType`` -- the shipped enumerators
  (``DEFINES.H:2758-2767``, ``:2667-2683``);
* ``fixed`` -- the 32-bit value, integer constructor and ASCII constructor
  (``FIXED.H:81-206``, ``FIXED.CPP:85-148``);
* ``TFixedIHeapClass<WarheadTypeClass>`` -- the bounded, de-virtualised heap
  (``HEAP.H:171-193``, ``HEAP.CPP:222-293``, ``:446-478``);
* ``CCINIClass`` -- the four ``INIClass`` readers ``Read_INI`` reaches
  (``INI.H:73``, ``INI.CPP:808-829``, ``:981-1021``, ``:1075-1097``).

Two mechanical pre-transforms are asserted here:

1. ``for (ArmorType armor = ...; armor++)`` becomes the explicit
   ``armor = (ArmorType)(armor + 1)`` -- clang rejects enum increment, MSVC
   accepts it;
2. the two ``strtok`` calls become ``warhead_strtok`` -- the C contract spelled
   inline in the stub, because ``libcshim`` has no ``strtok`` entry.

What the pre-pass does, idempotently:

1. asserts the routing, the two pre-transforms and the closure names;
2. compiles the extraction to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the stub's pinned values: both enums, the
   heap boundary, ``sizeof(WarheadTypeClass)``, and the five ASCII
   ``fixed`` spellings the harness pins.

Usage: prepare_warhead.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "warhead"

# The pinned closure values, printed by the probe and compared verbatim.
PROBE = r"""
#include "warhead.h"
#include <cstdio>
int main()
{
	std::printf("armor %d %d %d %d %d %d\n",
		(int)ARMOR_NONE, (int)ARMOR_WOOD, (int)ARMOR_ALUMINUM,
		(int)ARMOR_STEEL, (int)ARMOR_CONCRETE, (int)ARMOR_COUNT);
	std::printf("warhead %d %d %d %d\n",
		(int)WARHEAD_NONE, (int)WARHEAD_FIRST, (int)WARHEAD_NUKE,
		(int)WARHEAD_COUNT);
	std::printf("heap %d %d\n",
		(int)WARHEAD_HEAP_CAPACITY, (int)WARHEAD_HEAP_SLOT);
	std::printf("size %d\n", (int)sizeof(WarheadTypeClass));

	fixed one(1), half("50%"), onehalf("150%"), zero("0%");
	fixed nullascii((char const *)0);
	fixed decimal("25.5");
	std::printf("fixed %u %u %u %u %u %u\n",
		one.Raw_Bits(), half.Raw_Bits(), onehalf.Raw_Bits(),
		zero.Raw_Bits(), nullascii.Raw_Bits(), decimal.Raw_Bits());

	TFixedIHeapClass heap;
	std::printf("fresh %d %d\n", heap.Count(), heap.Capacity());
	WarheadTypeClass * first = heap.Alloc();
	WarheadTypeClass * second = heap.Alloc();
	std::printf("alloc %d %d %d\n", first ? 1 : 0, heap.ID(first), heap.ID(second));
	std::printf("ptr %d %d %d\n", heap.Ptr(0) == first, heap.Ptr(1) == second,
		heap.Count());
	heap.Free(first);
	std::printf("free %d %d %d\n", heap.Count(), heap.Ptr(0) == second,
		heap.Free(first));
	return 0;
}
"""

EXPECTED = (
    "armor 0 1 2 3 4 5",
    "warhead -1 0 7 8",
    "heap 16 128",
    "size 56",
    # 1, 50%, 150%, 0%, null, 25.5
    "fixed 65536 32768 98304 0 0 1671168",
    "fresh 0 16",
    "alloc 1 0 1",
    "ptr 1 1 2",
    # `FixedIHeapClass::Free` returns false even after a successful free.
    "free 1 1 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

# Names the closure must carry, and names it must not.
CLOSURE = (
    "ARMOR_NONE", "ARMOR_WOOD", "ARMOR_ALUMINUM", "ARMOR_STEEL",
    "ARMOR_CONCRETE", "ARMOR_COUNT", "ARMOR_FIRST",
    "WARHEAD_NONE", "WARHEAD_SA", "WARHEAD_HE", "WARHEAD_AP", "WARHEAD_FIRE",
    "WARHEAD_HOLLOW_POINT", "WARHEAD_TESLA", "WARHEAD_DOG", "WARHEAD_NUKE",
    "WARHEAD_COUNT", "WARHEAD_FIRST",
    "WARHEAD_HEAP_CAPACITY", "WARHEAD_HEAP_SLOT", "WarheadHeapStorage",
    "TFixedIHeapClass", "Alloc", "Free", "Ptr", "ID",
    "fixed", "PRECISION", "Raw_Bits",
    "CCINIClass", "Is_Present", "Get_Int", "Get_Bool", "Get_String",
    "warhead_strtok", "NoInitClass",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "ObjectClass",
             "HouseClass", "BuildingTypeClass", "WeaponTypeClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_warhead: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "warhead.cpp").read_text()
    header = (root / "warhead.h").read_text()
    stub = (root / "warheadstub.h").read_text()

    if cpp.count('#include "warhead.h"') != 1:
        fail("warhead.cpp does not route function.h at warhead.h")
    if "function.h" in cpp:
        fail("warhead.cpp still includes function.h")
    if cpp.count("TFixedIHeapClass Warheads;") != 1:
        fail("the Warheads global was not narrowed to the stub instantiation")
    if cpp.count("warhead_strtok(") != 2:
        fail("the two strtok calls are not routed at warhead_strtok")
    if "strtok(" in cpp.replace("warhead_strtok(", ""):
        fail("an unrouted strtok call survived")
    if cpp.count("armor = (ArmorType)(armor + 1)") != 2:
        fail("the two enum-increment loops were not rewritten")
    if "armor++)" in cpp:
        fail("an enum increment survived")

    guard = "#ifndef WARHEAD_H\n#define WARHEAD_H\n\n#include \"warheadstub.h\"\n"
    if guard not in header:
        fail("warhead.h does not include the stub after its guard")

    for name in CLOSURE:
        if name not in stub:
            fail("the stub is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef WARHEADSTUB_H",
                   "WARHEAD_HEAP_CAPACITY = 16",
                   "WARHEAD_HEAP_SLOT = 128",
                   "class CCINIClass",
                   "inline char * warhead_strtok",
                   "typedef enum ArmorType : unsigned char",
                   "typedef enum WarheadType : char",
                   "class WarheadTypeClass;"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    command = list(CLANG) + ["-I" + str(root), "-c", "warhead.cpp",
                             "-o", str(root / "warhead.o")]
    result = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        fail("the extraction does not compile:\n" + result.stderr)
    (root / "warhead.o").unlink(missing_ok=True)


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + ["-I" + str(root), str(source), "-o", str(binary)]
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 0:
            fail("the probe does not compile:\n" + result.stderr)
        run = subprocess.run([str(binary)], capture_output=True, text=True)
        if run.returncode != 0:
            fail("the probe exited %d" % run.returncode)
        lines = run.stdout.splitlines()
        if tuple(lines) != EXPECTED:
            fail("the probe values are %r, expected %r" % (lines, EXPECTED))


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "warhead.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_warhead: function.h routed at warheadstub.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
