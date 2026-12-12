#!/usr/bin/env python3
"""Normalise the ``globals`` extraction for cpp2rust.

``REDALERT/GLOBALS.CPP`` is 818 lines of namespace-scope variable
definitions -- the unit owns no functions. It includes ``function.h``, the
umbrella that pulls in the whole object model. Measured with
``tools/measure_units.py --defines shipped`` the unit is **208 own live
lines** (228 with the umbrella on).

The extraction (`cpp/extracted/globals/globals.cpp`) is the vendor file
verbatim apart from routing the umbrella at `globalsstub.h`, whose closure
(the shipped build defines, the enumerations and counts, `fixed`, and every
instantiated class narrowed to its reached surface) is translated with the
unit so the Rust and C++ halves of the differential harness run the same
closure. `fixed.h`/`fixed.cpp` are the shipped `FIXED.H`/`FIXED.CPP`,
copied from the `rules` extraction, so the ASCII constructor and the
`_1_2`/`_1_4`/`_3_4` constants are the shipped ones.

This script re-derives `globals.cpp` from the vendor tree (asserting the
unit is still 818 lines, the umbrella include is the only change, and the
`fixed` copies still match `rules`), asserts the stub carries the closure,
and compiles the extraction to 0 errors under the exact flags the harness
uses.
"""
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "rules"
ROOT = REPO / "cpp" / "extracted" / "globals"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT" / "GLOBALS.CPP"

VENDOR_LINES = 818
OWN_LIVE_LINES = 208

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

# Definitions the shipped live set owns. Each must survive verbatim.
REQUIRED_DEFINITIONS = (
    "bool IsVQ640 = false;",
    "cnc_ulong GameVersion = 0;",
    "bool Debug_Cheat = false;",
    "TFixedIHeapClass<AircraftClass>",
    "TFixedIHeapClass<SmudgeTypeClass>",
    "TeamFormDataStruct TeamFormData[HOUSE_COUNT];",
    "char _staging_buffer[32000];",
    "bool AntsEnabled = false;",
    "int MTankDistance = 15;",
    "int CarrierLaunchDelay = 60;",
    "fixed QuakeUnitDamage=0x300;",
    "fixed EngineerDamage=0x55;",
    "GraphicBufferClass\tSysMemPage(DEFAULT_SCREEN_WIDTH, 200, (void*)NULL);",
    "int\t\t\t\t\t\tScreenWidth=3072;",
    "bool\t\t\t\t\t\tInMovie = FALSE;",
    "char const * NameOverride[25];",
    "MissionControlClass MissionControl[MISSION_COUNT];",
    "char const * TutorialText[225];",
    "CCINIClass RuleINI;",
    "CCINIClass AftermathINI;",
    "RulesClass Rule;",
    "RemapControlType ColorRemaps[PCOLOR_COUNT];",
    "RandomClass NonCriticalRandomNumber;",
    "SelectedObjectsType CurrentObject;",
    "bool BreakoutAllowed = true;",
    "VoxType SpeakQueue = VOX_NONE;",
    "cnc_long Frame = 0;",
    "MonoClass MonoArray[DMONO_COUNT];",
    "DMonoType MonoPage = DMONO_STRESS;",
    "MouseClass Map;",
    "PaletteClass BlackPalette(RGBClass(0, 0, 0));",
    "PaletteClass WhitePalette(RGBClass(RGBClass::MAX_VALUE, RGBClass::MAX_VALUE, RGBClass::MAX_VALUE));",
    "QueueClass<EventClass, MAX_EVENTS> OutList;",
    "QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;",
    "DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];",
    "int NewMaxAheadFrame1;",
    "bool\tbAftermathMultiplayer;",
    "IPXManagerClass Ipx (",
    "IPXGlobalConnClass::COMMAND_AND_CONQUER0",
    "int WindowList[][9] = {",
    "int MenuList[][8]={",
    "GraphicViewPortClass\tSeenBuff(&VisiblePage, 0, 0, 3072, 3072);",
    "CDTimerClass<SystemTimerClass> FrameTimer;",
    "TheaterType LastTheater = THEATER_NONE;",
    "SpecialDialogType SpecialDialog = SDLG_NONE;",
    "int RequiredCD = -1;",
    "cnc_ulong LogLevelTime[ MAX_LOG_LEVEL ] = { 0 };",
    "TTimerClass<SystemTimerClass> TickCount = 0;",
    "int UnitBuildPenalty = 100;",
    "bool bAutoSonarPulse = false;",
    "bool MMXAvailable = false;",
    "bool RunningAsDLL = false;",
)

# Names the stub must carry (the closure the live lines reach).
STUB_REQUIRED = (
    "#define WIN32 1",
    "#define FIXIT_CSII 1",
    "#define FIXIT_VERSION_3 1",
    "#define TIMING_FIX 1",
    "#define RESFACTOR 2",
    "#define DEFAULT_SCREEN_WIDTH 356",
    "typedef enum HousesType : char",
    "HOUSE_COUNT,",
    "typedef enum MissionType : char",
    "MISSION_COUNT,",
    "typedef enum DMonoType : unsigned char",
    "DMONO_STRESS,",
    "typedef enum TheaterType : char",
    "THEATER_NONE = -1,",
    "typedef enum : unsigned char {\n\tSDLG_NONE,",
    "VOX_NONE = -1",
    "class RGBClass",
    "MAX_VALUE = 255",
    "class PaletteClass",
    "class GraphicBufferClass",
    "class GraphicViewPortClass",
    "class IPXManagerClass",
    "COMMAND_AND_CONQUER0 = 0xaa00",
    "template<class T> class TFixedIHeapClass",
    "template<class T, int N> class QueueClass",
    "template<class T> class DynamicVectorClass",
    "template<class T> class CDTimerClass",
    "template<class T> class TTimerClass",
    "class MissionControlClass",
    "IsRecruitable(true)",
    'Rate(".016")',
    '#include "fixed.h"',
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ('#include "function.h"',)


def fail(message):
    raise SystemExit("prepare_globals: %s" % message)


def extract() -> None:
    from cnc_long import pin_long, pin_long_file, ws_eq
    vendor = VENDOR.read_text()
    lines = vendor.splitlines()
    if len(lines) != VENDOR_LINES:
        fail("vendor GLOBALS.CPP is %d lines, expected %d"
             % (len(lines), VENDOR_LINES))
    if vendor.count('#include "function.h"') != 1:
        fail("vendor GLOBALS.CPP does not include function.h exactly once")
    extracted = vendor.replace('#include "function.h"',
                               '#include "globalsstub.h"', 1)
    if extracted == vendor:
        fail("umbrella routing changed nothing")
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / "globals.cpp").write_text(extracted)
    for name in ("fixed.h", "fixed.cpp"):
        shipped = (REPO / "cpp" / "extracted" / "rules" / name).read_bytes()
        # Compare/write pinned form: regen pins the local copies, so a
        # second run must not fail against the unpinned rules originals.
        pinned = pin_long(shipped.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
        local = ROOT / name
        if not ws_eq(local.exists() and local.read_bytes(), pinned):
            fail("%s differs from the rules extraction" % name)
        local.write_bytes(pinned)
    pin_long_file(ROOT / "globals.cpp")
    if (ROOT / "globalsstub.h").exists():
        pin_long_file(ROOT / "globalsstub.h")


def assert_closure() -> None:
    source = (ROOT / "globals.cpp").read_text()
    for needle in UMBRELLA_NAMES:
        if needle in source:
            fail("umbrella survived: %s" % needle)
    for needle in REQUIRED_DEFINITIONS:
        if needle not in source:
            fail("globals.cpp is missing: %s" % needle)
    stub = (ROOT / "globalsstub.h").read_text()
    for needle in STUB_REQUIRED:
        if needle not in stub:
            fail("globalsstub.h is missing: %s" % needle)


def compile_all() -> None:
    for name in ("globals.cpp", "fixed.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I%s" % ROOT,
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-c", str(ROOT / name),
                           "-o", "/tmp/cnc_globals_prepare.o"],
            capture_output=True, text=True)
        if result.returncode != 0:
            errors = [ln for ln in result.stderr.splitlines()
                      if "error:" in ln]
            fail("%s does not compile:\n%s"
                 % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main() -> int:
    extract()
    from cnc_long import pin_long_file
    for f in sorted(ROOT.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    assert_closure()
    compile_all()
    print("prepare_globals: %d vendor lines, %d own live lines (shipped), "
          "extraction compiles" % (VENDOR_LINES, OWN_LIVE_LINES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
