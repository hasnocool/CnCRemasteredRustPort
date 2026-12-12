#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Storage for the debugtdstub.h closure: the game globals and recorder
// statics the live lines of TIBERIANDAWN/DEBUG.CPP reach. This file is the
// second translation unit of the extraction (the rulesstub.cpp shape): the
// C++ harness links it, and cpp2rust translates it so the Rust half owns
// the same storage.
#include "debugtdstub.h"

bool Debug_Flag = false;
bool Debug_Cheat = false;
bool Debug_Find_Path = false;
bool Debug_Icon = false;
bool Debug_Unshroud = false;
bool Debug_Instant_Build = false;
bool ScreenRecording = false;
int NetMonoMode = 0;
int NewMonoMode = 0;
int MonoPage = 0;
MonoClass MonoArray[16];
int ScenarioInit = 0;
HouseClass * PlayerPtr = 0;
MapClass Map;
SelectedObjectsClass CurrentObject;
BuildingHeapClass Buildings;
TeamHeapClass Teams;
LogicClass Logic;
GraphicBufferClass SeenBuff;
GraphicBufferClass * LogicPage = 0;
GameType GameToPlay = GAME_NORMAL;
WeaponTypeClass Weapons[WEAPON_COUNT];

int StubMouseX = 0;
int StubMouseY = 0;
int StubSoundCalls = 0;
int StubExplosionCalls = 0;
unsigned int StubExplosionStrength = 0;
COORDINATE StubExplosionCoord = 0;
WarheadType StubExplosionWarhead = WARHEAD_NONE;
int StubGdiEndingCalls = 0;
cnc_long StubHeapSize = 0;
cnc_long StubRamFree = 0;
cnc_long StubTotalRamFree = 0;
int StubSetLogicPageCalls = 0;
int StubAircraftConstructCalls = 0;
AircraftType StubLastAircraftType = AIRCRAFT_NONE;
HousesType StubLastAircraftHouse = HOUSE_NONE;
int StubAircraftUnlimboCalls = 0;
COORDINATE StubLastUnlimboCoord = 0;
DirType StubLastUnlimboDir = DIR_N;
int StubAnimCalls = 0;
AnimType StubLastAnim = ANIM_NONE;
COORDINATE StubLastAnimCoord = 0;

int MonoClass::Enabled = 0;
MonoClass * MonoClass::PageUsage[16];
int MonoClass::EnableCalls = 0;
int MonoClass::DisableCalls = 0;

HouseClass * HouseClass::AsPointerResult = 0;
int HouseClass::AsPointerCalls = 0;
HousesType HouseClass::LastAsPointerHouse = HOUSE_NONE;

int Keyboard::ClearCalls = 0;
int Keyboard::CheckCalls = 0;
int Keyboard::GetCalls = 0;
int Keyboard::CheckResult = 0;
int Keyboard::GetResult = 0;
