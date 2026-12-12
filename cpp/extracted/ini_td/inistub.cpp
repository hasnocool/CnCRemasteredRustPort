#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The state the ini_td closure keeps out of the translation. The Rust
// side carries the identical state in `tools/patch_ini_td_output.py`'s
// published definitions; the differential harness drives both with the
// same files, heaps and recorder values and compares every observable.
#include "ini.h"

unsigned int CNC_Ini_RandomState = 1;
int CNC_Ini_RandomCalls = 0;
bool CNC_Ini_UnlimboResult = true;
bool CNC_Ini_ForceCDResult = true;
bool CNC_Ini_MapReadBinaryResult = true;
bool CNC_Ini_MapReadBinaryFileResult = true;
bool CNC_Ini_InRadarResult = true;
ThemeType CNC_Ini_ThemeFromName = THEME_NONE;
HousesType CNC_Ini_HouseFromNameResult = HOUSE_GOOD;
int CNC_Ini_ClearScenarioCalls = 0;
int CNC_Ini_FixupScenarioCalls = 0;
int CNC_Ini_ForceCDCalls = 0;
int CNC_Ini_ForceCDLastArg = 0;
int CNC_Ini_ProgEndCalls = 0;
char CNC_Ini_ProgEndLast[128] = "";
int CNC_Ini_DebugPrintCalls = 0;
char CNC_Ini_DebugPrintLast[128] = "";
int CNC_Ini_GlyphXAssignCalls = 0;
int CNC_Ini_CallBackCalls = 0;
int CNC_Ini_ThemeFromNameCalls = 0;
char CNC_Ini_ThemeFromNameLast[64] = "";
char CNC_Ini_ThemeBaseName[64] = "";
int CNC_Ini_HouseFromNameCalls = 0;
char CNC_Ini_HouseFromNameLast[64] = "";
unsigned int CNC_Ini_ReadINIMask = 0;
int CNC_Ini_ReadINITotal = 0;
unsigned int CNC_Ini_WriteINIMask = 0;
int CNC_Ini_WriteINITotal = 0;
int CNC_Ini_MapReadBinaryCalls = 0;
int CNC_Ini_MapReadBinaryFileCalls = 0;
int CNC_Ini_MapWriteBinaryCalls = 0;
int CNC_Ini_MapOverpassCalls = 0;
int CNC_Ini_MapPlaceCrateCalls = 0;
int CNC_Ini_ObjectsCreated = 0;
int CNC_Ini_TriggerCreated = 0;
int CNC_Ini_CreatedUnitTypes[512] = {};
int CNC_Ini_CreatedUnitHouses[512] = {};
int CNC_Ini_CreatedUnitCount = 0;
int CNC_Ini_CreatedInfantryTypes[512] = {};
int CNC_Ini_CreatedInfantryHouses[512] = {};
int CNC_Ini_CreatedInfantryCount = 0;

CNCIniFileEntry CNC_Ini_Files[16] = {};
int CNC_Ini_FilesCount = 0;
CNCIniTriggerEntry CNC_Ini_Triggers[16] = {};
int CNC_Ini_TriggersCount = 0;

static char CNC_Ini_ShapeStorage[16384] = {};
char *_ShapeBuffer = CNC_Ini_ShapeStorage;
cnc_ulong _ShapeBufferSize = 16384;
int ScenarioInit = 0;
unsigned Scenario = 0;
cnc_ulong ScenarioCRC = 0;
int RequiredCD = 0;
GameType GameToPlay = GAME_NORMAL;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_NONE;
unsigned BuildLevel = 0;
char ScenarioName[_MAX_FNAME + _MAX_EXT] = "";
char BriefingText[512] = "";
char IntroMovie[_MAX_FNAME + _MAX_EXT] = "";
char BriefMovie[_MAX_FNAME + _MAX_EXT] = "";
char WinMovie[_MAX_FNAME + _MAX_EXT] = "";
char WinMovie2[_MAX_FNAME + _MAX_EXT] = "";
char WinMovie3[_MAX_FNAME + _MAX_EXT] = "";
char WinMovie4[_MAX_FNAME + _MAX_EXT] = "";
char LoseMovie[_MAX_FNAME + _MAX_EXT] = "";
char ActionMovie[_MAX_FNAME + _MAX_EXT] = "";
char MovieThemeName[_MAX_FNAME + _MAX_EXT] = "";
HouseClass *PlayerPtr = NULL;
HousesType Whom = HOUSE_NONE;
int CarryOverMoney = 0;
int CarryOverCap = 0;
int CarryOverPercent = 0;
ThemeType TransitTheme = THEME_NONE;
bool AreThingiesEnabled = false;
bool RunningAsDLL = false;
bool Debug_Map = false;
int MPlayerCount = 0;
int MPlayerMax = 0;
unsigned char MPlayerLocalID = 0;
int MPlayerBases = 0;
int MPlayerCredits = 0;
int MPlayerGoodies = 0;
int MPlayerGhosts = 0;
int MPlayerUnitCount = 0;
unsigned char MPlayerID[MAX_PLAYERS] = {};
HousesType MPlayerHouses[MAX_PLAYERS] = {};
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX] = {};
int MPlayerBlitz = 0;
CELL Waypoint[WAYPT_COUNT] = {-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1};
TriggerClass *CellTriggers[MAP_CELL_TOTAL] = {};
MapClass Map;
BaseClass Base;
ThemeControlClass Theme;
SpecialClass Special;
CNCIniBuildingHeap Buildings;
CNCIniUnitHeap Units;
CNCIniInfantryHeap Infantry;
HouseClass CNC_Ini_Houses[HOUSE_COUNT];
HouseTypeClass CNC_Ini_HouseTypes[HOUSE_COUNT] = {
	HouseTypeClass(),
};

struct CNCIniHouseTypeInit {
	CNCIniHouseTypeInit(void)
	{
		/* Prefixes as the shipped Set_Scenario_Name comments spell them
		** ('G'/'B'/'J'/'M'); IniNames as the INI defaults spell them. */
		CNC_Ini_HouseTypes[HOUSE_GOOD].Prefix = 'G';
		strcpy(CNC_Ini_HouseTypes[HOUSE_GOOD].IniName, "GoodGuy");
		CNC_Ini_HouseTypes[HOUSE_BAD].Prefix = 'B';
		strcpy(CNC_Ini_HouseTypes[HOUSE_BAD].IniName, "BadGuy");
		CNC_Ini_HouseTypes[HOUSE_NEUTRAL].Prefix = 'N';
		strcpy(CNC_Ini_HouseTypes[HOUSE_NEUTRAL].IniName, "Neutral");
		CNC_Ini_HouseTypes[HOUSE_JP].Prefix = 'J';
		strcpy(CNC_Ini_HouseTypes[HOUSE_JP].IniName, "JP");
		for (int i = HOUSE_MULTI1; i < HOUSE_COUNT; i++) {
			CNC_Ini_HouseTypes[i].Prefix = 'M';
			sprintf(CNC_Ini_HouseTypes[i].IniName, "Multi%d", i - HOUSE_MULTI1 + 1);
		}
		for (int i = 0; i < HOUSE_COUNT; i++) {
			CNC_Ini_Houses[i].Class = &CNC_Ini_HouseTypes[i];
		}
	}
};
static CNCIniHouseTypeInit CNC_Ini_HouseTypeInitInstance;
