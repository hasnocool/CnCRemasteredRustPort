#!/usr/bin/env python3
"""Normalise the ``globals_td`` extraction for cpp2rust.

``TIBERIANDAWN/GLOBALS.CPP`` is 1052 lines of namespace-scope variable
definitions -- the unit owns no functions. It includes ``function.h``, the
umbrella that pulls in the whole object model. Measured with
``tools/measure_units.py --defines shipped`` the unit is **392 own live
lines** (394 with the umbrella on).

The extraction (`cpp/extracted/globals_td/globals.cpp`) is the vendor file
verbatim apart from routing the umbrella at `globalsstub.h`, whose closure
(the shipped build defines, the enumerations and counts, and every
instantiated class narrowed to its reached surface) is translated with the
unit so the Rust and C++ halves of the differential harness run the same
closure. TD's unit owns no `fixed` global, so unlike the RA twin there is
no `fixed.h`/`fixed.cpp` copy.

This script re-derives `globals.cpp` from the vendor tree (asserting the
unit is still 1052 lines and the umbrella include is the only change),
asserts the stub carries the closure, and compiles the extraction to 0
errors under the exact flags the harness uses.
"""
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ROOT = REPO / "cpp" / "extracted" / "globals_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "GLOBALS.CPP"

VENDOR_LINES = 1052
OWN_LIVE_LINES = 392

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

# Definitions the shipped live set owns. Each must survive verbatim.
REQUIRED_DEFINITIONS = (
    "bool Debug_Cheat = false;",
    "int  In_Debugger = 0;",
    "bool Debug_Instant_Build = false;",
    "TFixedIHeapClass<UnitClass>",
    "TFixedIHeapClass<HouseClass>",
    "bool IsV107 = false;",
    'char OverridePath[128]=".";',
    "SelectedObjectsType CurrentObject;",
    "char VersionText[16];",
    "bool BreakoutAllowed = true;",
    "char IntroMovie[_MAX_FNAME+_MAX_EXT];",
    "char BriefingText[512];",
    "ThemeType TransitTheme = THEME_NONE;",
    "CELL Views[4];",
    "VoxType SpeakQueue = VOX_NONE;",
    "bool AllowVoice = true;",
    "int CrateCount;",
    "TCountDownTimerClass CrateTimer;",
    "long Frame = 0;",
    "void * SpeechBuffer;",
    "StructType SabotagedType;",
    "bool TempleIoned = false;",
    "MonoClass MonoArray[MonoClass::MAX_MONO_PAGES];",
    "int MonoPage;",
    "bool GameInFocus = true;",
    "MixFileClass *TheaterData = NULL;",
    "MixFileClass *TheaterIcons = NULL;",
    "GameOptionsClass Options;",
    "LogicClass Logic;",
    "MouseClass Map;",
    "RulesClass Rule;",
    "HousesType Whom;",
    "unsigned Scenario;",
    "ScenarioPlayerType ScenPlayer;",
    "ScenarioDirType ScenDir;",
    "ScenarioVarType ScenVar;",
    "unsigned BuildLevel = 3;",
    "unsigned long ScenarioCRC;",
    "char const * SystemStrings;",
    "void const *Green12FontPtr;",
    "HouseClass * PlayerPtr;",
    "unsigned char *GamePalette;",
    "QueueClass<EventClass, MAX_EVENTS> OutList;",
    "QueueClass<EventClass, (MAX_EVENTS * 8)> DoList;",
    "DynamicVectorClass<TriggerClass *> CellTriggers;",
    "DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];",
    "CELL Waypoint[WAYPT_COUNT];",
    "BaseClass Base;",
    "GameType GameToPlay = GAME_NORMAL;",
    "CommProtocolType CommProtocol;",
    'CCFileClass RecordFile ("RECORD.BIN");',
    "ModemGameType ModemGameToPlay;",
    "int ColorUsed[MAX_MPLAYER_COLORS];",
    "char MPlayerName[MPLAYER_NAME_MAX];",
    "int MPlayerGColors[MAX_MPLAYER_COLORS] = {",
    "char MPlayerDescriptions[100][40];",
    "DynamicVectorClass <char *> MPlayerScenarios;",
    "int MPlayerMax = 6;",
    "int MPlayerUnitCount = 10;",
    "int MPlayerCountMin[2] = {1,0};",
    "unsigned long MPlayerMaxAhead = 3;",
    "unsigned char MPlayerID [MAX_PLAYERS];",
    "MessageListClass Messages;",
    "IPXAddressClass MessageAddress;",
    "char LastMessage[MAX_MESSAGE_LENGTH];",
    "MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];",
    "int TheirProcessTime[MAX_PLAYERS - 1];",
    "char *GlobalPacketNames[] = {",
    "char *SerialPacketNames[] = {",
    "long TrapFrame = 0x7fffffff;",
    "RTTIType TrapObjType = RTTI_NONE;",
    "TrapObjectType TrapObject = {NULL};",
    "COORDINATE TrapCoord = 0;",
    "IPXManagerClass Ipx (",
    "IPXGlobalConnClass::COMMAND_AND_CONQUER);",
    "int IsBridge = 0;",
    "bool NetProtect = true;",
    "GlobalPacketType GPacket;",
    "int MetaSize = ((546 - sizeof(CommHeaderType)) / sizeof(EventClass) ) * sizeof(EventClass);",
    "int Seed = 0;",
    "long *RandSeedPtr;",
    "int WindowList[][8] = {",
    "int MenuList[][8]={",
    "GraphicViewPortClass\tSeenBuff(&VisiblePage, 0,0,1536,1536);",
    "GraphicBufferClass\t\tSysMemPage(DEFAULT_SCREEN_WIDTH, 200, (void*)NULL);",
    "CountDownTimerClass\tFrameTimer(BT_SYSTEM, 0L);",
    "TimerClass ProcessTimer;",
    "SpecialDialogType SpecialDialog = SDLG_NONE;",
    "DynamicVectorClass <NodeNameType *> Games;",
    "int RequiredCD = -1;",
    "int AreThingiesEnabled = false;",
    "WinTimerClass\t*WindowsTimer=NULL;",
    "char *\t\t\t\tArgv[20];",
    "WWKeyboardClass\tKbd;",
    "int\t\t\t\t\tScreenWidth=1536;",
    "WWMouseClass\t\t*WWMouse = NULL;",
    "BOOL\t\t\t\tInMovie = FALSE;",
    "TheaterType\t\tLastTheater = THEATER_NONE;",
    "bool RunningAsDLL = false;",
)

# Names the stub must carry (the closure the live lines reach).
STUB_REQUIRED = (
    "#define WIN32 1",
    "#define PATCH 1",
    "#define DEFAULT_SCREEN_WIDTH 768",
    "#define _MAX_FNAME 256",
    "#define _MAX_EXT 256",
    "#define MAX_EVENTS 256",
    "#define MAX_PLAYERS 6",
    "#define WAYPT_COUNT 28",
    "#define VIRGIN_SOCKET 0x8813",
    "typedef enum HousesType : char",
    "HOUSE_COUNT,",
    "typedef enum ThemeType : char",
    "THEME_NONE = -1,",
    "typedef enum VoxType : char",
    "VOX_NONE = -1",
    "typedef enum StructType : char",
    "STRUCT_NONE = -1",
    "typedef enum GameType : unsigned char",
    "GAME_NORMAL,",
    "typedef enum TheaterType : char",
    "THEATER_NONE = -1,",
    "typedef enum : unsigned char {\n\tCC_GDI_COLOR = YELLOW,",
    "CC_BLUE_GREY = LTBLUE,",
    "typedef enum BaseTimerEnum",
    "BT_SYSTEM,",
    "class MonoClass",
    "MAX_MONO_PAGES = 16",
    "class CCFileClass",
    "class CountDownTimerClass",
    "class TCountDownTimerClass",
    "class TimerClass",
    "class GraphicBufferClass",
    "class GraphicViewPortClass",
    "class IPXManagerClass",
    "COMMAND_AND_CONQUER = 0xaa01",
    "template<class T> class TFixedIHeapClass",
    "template<class T, int N> class QueueClass",
    "template<class T> class DynamicVectorClass",
    "typedef struct {\n\tunion {",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ('#include "function.h"',)


def fail(message):
    raise SystemExit("prepare_globals_td: %s" % message)


def extract() -> None:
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
    result = subprocess.run(
        list(CLANG) + ["-I%s" % ROOT,
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(ROOT / "globals.cpp"),
                       "-o", "/tmp/cnc_globals_td_prepare.o"],
        capture_output=True, text=True)
    if result.returncode != 0:
        errors = [ln for ln in result.stderr.splitlines()
                  if "error:" in ln]
        fail("globals.cpp does not compile:\n%s"
             % ("\n".join(errors[:8]) or result.stderr.strip()))


def main() -> int:
    extract()
    assert_closure()
    compile_all()
    print("prepare_globals_td: %d vendor lines, %d own live lines (shipped), "
          "extraction compiles" % (VENDOR_LINES, OWN_LIVE_LINES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
