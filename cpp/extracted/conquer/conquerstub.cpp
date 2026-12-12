#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure definitions for REDALERT/CONQUER.CPP (cnc_conquer).
#include "conquerstub.h"
int CNC_Rec_Select = 0;
int CNC_Rec_Unselect = 0;
int CNC_Rec_CenterMap = 0;
int CNC_Rec_FlagRedraw = 0;
int CNC_Rec_OutListAdd = 0;
int CNC_Rec_HelpText = 0;
int CNC_Rec_ScrollMap = 0;
int CNC_Rec_PaletteSet = 0;
int CNC_Rec_ThemeStop = 0;
int CNC_Rec_ThemeAI = 0;
int CNC_Rec_QueueAI = 0;
int CNC_Rec_SoundCallback = 0;
int CNC_Rec_SpeakAI = 0;
int CNC_Rec_RecordWrite = 0;
int CNC_Rec_RecordRead = 0;
int CNC_Rec_PlayMovieGlyphX = 0;
int CNC_Rec_DLLDraw = 0;
int CNC_Rec_GlyphDebug = 0;
int CNC_Rec_MouseErase = 0;
int CNC_Rec_SetTactical = 0;
int CNC_Rec_SelectThese = 0;
int CNC_Rec_SidebarScroll = 0;
int CNC_Rec_PrevNext = 0;
int CNC_Rec_Mark = 0;
int CNC_Rec_MonoCursor = 0;
int CNC_Rec_Bench = 0;
int CNC_InitGame_Result = 1;
int CNC_SelectGame_Count = 0;
PaletteClass GamePalette;
PaletteClass InGamePalette;
PaletteClass BlackPalette;
RGBClass BlackColor;
RGBClass WhiteColor(255, 255, 255);
UnitTypeClass CNC_UnitTypeTable[UNIT_COUNT];
VesselTypeClass CNC_VesselTypeTable[VESSEL_COUNT];
BuildingTypeClass CNC_BuildingTypeTable[STRUCT_COUNT];
InfantryTypeClass CNC_InfantryTypeTable[INFANTRY_COUNT];
AircraftTypeClass CNC_AircraftTypeTable[AIRCRAFT_COUNT];
HouseClass CNC_HouseTable[HOUSE_COUNT];
static HouseTypeClass CNC_HouseTypeTable[HOUSE_COUNT];
ObjectVector CurrentObject;
BuildingHeap Buildings;
UnitHeap Units;
VesselHeap Vessels;
InfantryHeap Infantry;
AircraftHeap Aircraft;
EventVector OutList;
SessionClass Session;
DisplayClass Map;
ThemeClass Theme;
OptionsClass Options;
SpecialClass Special;
ScenarioClass Scen;
VortexClass ChronalVortex;
DDEClass DDEServer;
TcpipManagerClass Winsock;
IPXManagerClass Ipx;
WWKeyboardClass * Keyboard = NULL;
WWMouseClass * WWMouse = NULL;
LogicClass Logic;
ScoreClass Score;
TeamFormDataStruct TeamFormData[HOUSE_COUNT];
HouseClass * PlayerPtr = NULL;
GraphicBufferClass * LogicPage = NULL;
GraphicBufferClass HidPage;
GraphicBufferClass HiddenPage;
GraphicBufferClass VisiblePage;
GraphicBufferClass SysMemPage;
GraphicBufferClass VQ640;
unsigned char * _ShapeBuffer = NULL;
int WindowList[9][4];
bool RunningAsDLL = false;
int ScenarioInit = 0;
bool GameActive = true;
bool GameInFocus = true;
bool PlayerWins = false;
bool PlayerLoses = false;
bool PlayerRestarts = false;
bool TimeQuake = false;
bool AllowVoice = true;
bool Debug_Flag = false;
bool Debug_Map = false;
bool Debug_Check_Map = false;
bool Debug_Rotate = false;
bool Debug_Trap_Check_Heap = false;
bool GameStatisticsPacketSent = false;
void * PacketLater = NULL;
bool ConnectionLost = false;
bool SpawnedFromWChat = false;
bool IsVQ640 = false;
int SampleType = 0;
cnc_ulong Frame = 0;
cnc_ulong TickCount = 0;
int FrameTimer = 0;
int SpareTicks = 0;
SpecialDialogType SpecialDialog = SDLG_NONE;
int FastKey = 0;
MixFileClass * MoviesMix = NULL;
MixFileClass * GeneralMix = NULL;
MixFileClass * ScoreMix = NULL;
MixFileClass * MainMix = NULL;
COORDINATE FormMove = 0;
SpeedType FormSpeed = SPEED_NONE;
SpeedType FormMaxSpeed = SPEED_NONE;
LayerClass DisplayClass::Layer[LAYER_COUNT];
void const * DisplayClass::SpecialGhost = NULL;
void const * DisplayClass::FadingShade = NULL;
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE", "TEMPERAT", "TEM"},
	{"SNOW", "SNOW", "SNO"},
	{"INTERIOR", "INTERIOR", "INT"},
};
char const * const SourceName[SOURCE_COUNT] = {
	"North", "East", "South", "West", "Air",
};
char const * const CrateNames[CRATE_COUNT] = {
	"Money", "Unit", "ParaBomb", "HealBase", "Cloak", "Explosion",
	"Napalm", "Squad", "Darkness", "Reveal", "Sonar", "Armor", "Speed",
	"Firepower", "ICBM", "TimeQuake", "Invulnerability", "ChronalVortex",
};
char const * const VQName[VQ_COUNT] = {
	"AAGUN",
	"MIG",
	"SFROZEN",
	"AIRFIELD",
	"BATTLE",
	"BMAP",
	"BOMBRUN",
	"DPTHCHRG",
	"GRVESTNE",
	"MONTPASS",
	"MTNKFACT",
	"CRONTEST",
	"OILDRUM",
	"ALLIEND",
	"RADRRAID",
	"SHIPYARD",
	"SHORBOMB",
	"SITDUCK",
	"SLNTSRVC",
	"SNOWBASE",
	"EXECUTE",
	"REDINTRO",
	"NUKESTOK",
	"V2ROCKET",
	"SEARCH",
	"BINOC",
	"ELEVATOR",
	"FROZEN",
	"MCV",
	"SHIPSINK",
	"SOVMCV",
	"TRINITY",
	"ALLYMORF",
	"APCESCPE",
	"BRDGTILT",
	"CRONFAIL",
	"STRAFE",
	"DESTROYR",
	"DOUBLE",
	"FLARE",
	"SNSTRAFE",
	"LANDING",
	"ONTHPRWL",
	"OVERRUN",
	"SNOWBOMB",
	"SOVCEMET",
	"TAKE_OFF",
	"TESLA",
	"SOVIET8",
	"SPOTTER",
	"ALLY1",
	"ALLY2",
	"ALLY4",
	"SOVFINAL",
	"ASSESS",
	"SOVIET10",
	"DUD",
	"MCV_LAND",
	"MCVBRDGE",
	"PERISCOP",
	"SHORBOM1",
	"SHORBOM2",
	"SOVBATL",
	"SOVTSTAR",
	"AFTRMATH",
	"SOVIET11",
	"MASASSLT",
	"ENGLISH",
	"SOVIET1",
	"SOVIET2",
	"SOVIET3",
	"SOVIET4",
	"SOVIET5",
	"SOVIET6",
	"SOVIET7",
	"PROLOG",
	"AVERTED",
	"COUNTDWN",
	"MOVINGIN",
	"ALLY10",
	"ALLY12",
	"ALLY5",
	"ALLY6",
	"ALLY8",
	"TANYA1",
	"TANYA2",
	"ALLY10B",
	"ALLY11",
	"ALLY14",
	"ALLY9",
	"SPY",
	"TOOFAR",
	"SOVIET12",
	"SOVIET13",
	"SOVIET9",
	"BEACHEAD",
	"SOVIET14",
	"SIZZLE",
	"SIZZLE2",
	"ANTEND",
	"ANTINTRO",
	"RETALIATION_ALLIED1",
	"RETALIATION_ALLIED2",
	"RETALIATION_ALLIED3",
	"RETALIATION_ALLIED4",
	"RETALIATION_ALLIED5",
	"RETALIATION_ALLIED6",
	"RETALIATION_ALLIED7",
	"RETALIATION_ALLIED8",
	"RETALIATION_ALLIED9",
	"RETALIATION_ALLIED10",
	"RETALIATION_SOVIET1",
	"RETALIATION_SOVIET2",
	"RETALIATION_SOVIET3",
	"RETALIATION_SOVIET4",
	"RETALIATION_SOVIET5",
	"RETALIATION_SOVIET6",
	"RETALIATION_SOVIET7",
	"RETALIATION_SOVIET8",
	"RETALIATION_SOVIET9",
	"RETALIATION_SOVIET10",
	"RETALIATION_WINA",
	"RETALIATION_WINS",
	"RETALIATION_ANTS"
};
void CNC_Conquer_RecReset(void) {
	CNC_Rec_Select = CNC_Rec_Unselect = CNC_Rec_CenterMap = CNC_Rec_FlagRedraw = 0;
	CNC_Rec_OutListAdd = CNC_Rec_HelpText = CNC_Rec_ScrollMap = CNC_Rec_PaletteSet = 0;
	CNC_Rec_ThemeStop = CNC_Rec_ThemeAI = CNC_Rec_QueueAI = CNC_Rec_SoundCallback = 0;
	CNC_Rec_SpeakAI = CNC_Rec_RecordWrite = CNC_Rec_RecordRead = CNC_Rec_PlayMovieGlyphX = 0;
	CNC_Rec_DLLDraw = CNC_Rec_GlyphDebug = CNC_Rec_MouseErase = CNC_Rec_SetTactical = 0;
	CNC_Rec_SelectThese = CNC_Rec_SidebarScroll = CNC_Rec_PrevNext = CNC_Rec_Mark = 0;
	CNC_Rec_MonoCursor = CNC_Rec_Bench = 0;
}
void CNC_Conquer_TablesInit(void) {
	for (int i = 0; i < UNIT_COUNT; i++) { CNC_UnitTypeTable[i].IType = i; CNC_UnitTypeTable[i].IRTTI = RTTI_UNITTYPE; CNC_UnitTypeTable[i].Type = (UnitType)i; }
	for (int i = 0; i < VESSEL_COUNT; i++) { CNC_VesselTypeTable[i].IType = i; CNC_VesselTypeTable[i].IRTTI = RTTI_VESSELTYPE; CNC_VesselTypeTable[i].Type = (VesselType)i; }
	for (int i = 0; i < STRUCT_COUNT; i++) { CNC_BuildingTypeTable[i].IType = i; CNC_BuildingTypeTable[i].IRTTI = RTTI_BUILDINGTYPE; CNC_BuildingTypeTable[i].Type = (StructType)i; }
	for (int i = 0; i < INFANTRY_COUNT; i++) { CNC_InfantryTypeTable[i].IType = i; CNC_InfantryTypeTable[i].IRTTI = RTTI_INFANTRYTYPE; CNC_InfantryTypeTable[i].Type = (InfantryType)i; }
	for (int i = 0; i < AIRCRAFT_COUNT; i++) { CNC_AircraftTypeTable[i].IType = i; CNC_AircraftTypeTable[i].IRTTI = RTTI_AIRCRAFTTYPE; CNC_AircraftTypeTable[i].Type = (AircraftType)i; }
	for (int i = 0; i < HOUSE_COUNT; i++) { CNC_HouseTypeTable[i].House = (HousesType)i; CNC_HouseTable[i].Class = &CNC_HouseTypeTable[i]; }
}
void CNC_Conquer_Units_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Units.P[idx] = (UnitClass *)p; if (idx >= Units.ActiveCount) Units.ActiveCount = idx + 1; } }
void CNC_Conquer_Vessels_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Vessels.P[idx] = (VesselClass *)p; if (idx >= Vessels.ActiveCount) Vessels.ActiveCount = idx + 1; } }
void CNC_Conquer_Infantry_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Infantry.P[idx] = (InfantryClass *)p; if (idx >= Infantry.ActiveCount) Infantry.ActiveCount = idx + 1; } }
void CNC_Conquer_Aircraft_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Aircraft.P[idx] = (AircraftClass *)p; if (idx >= Aircraft.ActiveCount) Aircraft.ActiveCount = idx + 1; } }
void CNC_Conquer_Buildings_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Buildings.P[idx] = (BuildingClass *)p; if (idx >= Buildings.ActiveCount) Buildings.ActiveCount = idx + 1; } }
void CNC_Conquer_Current_Add(void * p) { CurrentObject.Add((ObjectClass *)p); }
void CNC_Conquer_Current_Clear(void) { CurrentObject.N = 0; }
void CNC_Conquer_OutList_Clear(void) { OutList.N = 0; }
HousesType HouseTypeClass::From_Name(char const * name) {
	static char const * const names[HOUSE_COUNT] = {
		"Spain", "Greece", "USSR", "England", "Ukraine", "Germany",
		"France", "Turkey", "Good", "Bad", "Neutral", "JP",
		"Multi1", "Multi2", "Multi3", "Multi4", "Multi5", "Multi6",
		"Multi7", "Multi8",
	};
	if (!name) return HOUSE_NONE;
	for (int i = 0; i < HOUSE_COUNT; i++) if (stricmp(name, names[i]) == 0) return (HousesType)i;
	return HOUSE_NONE;
}
HouseClass * HouseClass::As_Pointer(HousesType h) {
	if ((int)h < 0 || (int)h >= HOUSE_COUNT) return NULL;
	return &CNC_HouseTable[h];
}
ObjectClass * As_Object(TARGET target) {
	for (int i = 0; i < CurrentObject.Count(); i++) if (CurrentObject[i]->TargetValue == target) return CurrentObject[i];
	for (int i = 0; i < Units.Count(); i++) if (Units.Ptr(i) && Units.Ptr(i)->TargetValue == target) return Units.Ptr(i);
	for (int i = 0; i < Vessels.Count(); i++) if (Vessels.Ptr(i) && Vessels.Ptr(i)->TargetValue == target) return Vessels.Ptr(i);
	for (int i = 0; i < Infantry.Count(); i++) if (Infantry.Ptr(i) && Infantry.Ptr(i)->TargetValue == target) return Infantry.Ptr(i);
	for (int i = 0; i < Aircraft.Count(); i++) if (Aircraft.Ptr(i) && Aircraft.Ptr(i)->TargetValue == target) return Aircraft.Ptr(i);
	for (int i = 0; i < Buildings.Count(); i++) if (Buildings.Ptr(i) && Buildings.Ptr(i)->TargetValue == target) return Buildings.Ptr(i);
	return NULL;
}
bool Init_Game(int, char **) { return CNC_InitGame_Result != 0; }
bool Select_Game(bool) { if (CNC_SelectGame_Count > 0) { CNC_SelectGame_Count--; return true; } return false; }
void Hide_Mouse(void) {}
void Show_Mouse(void) {}
void Register_Game_Start_Time(void) {}
void Register_Game_End_Time(void) {}
void Send_Statistics_Packet(void) {}
void Special_Dialog(void) {}
bool Surrender_Dialog(int) { return false; }
void Queue_Options(void) {}
void Sound_Callback(void) { CNC_Rec_SoundCallback++; }
void Speak_AI(void) { CNC_Rec_SpeakAI++; }
void Queue_AI(void) { CNC_Rec_QueueAI++; }
void Do_Win(void) {}
void Do_Lose(void) {}
void Do_Restart(void) {}
void Mono_Set_Cursor(int, int) { CNC_Rec_MonoCursor++; }
void Check_For_Focus_Loss(void) {}
void Reallocate_Big_Shape_Buffer(void) {}
void BStart(int) { CNC_Rec_Bench++; }
void BEnd(int) { CNC_Rec_Bench++; }
char const * Text_String(int) { return ""; }
void GlyphX_Debug_Print(char const *) { CNC_Rec_GlyphDebug++; }
void Play_Movie_GlyphX(char const *, ThemeType, bool) { CNC_Rec_PlayMovieGlyphX++; }
bool Spawn_WChat(bool) { return false; }
int Get_Build_Frame_Width(void const *) { return 0; }
int Get_Build_Frame_Height(void const *) { return 0; }
int Get_Build_Frame_Count(void const *) { return 0; }
cnc_ulong Build_Frame(void const *, int, void *) { return 0; }
void Buffer_Frame_To_Page(int, int, int, int, unsigned char *, GraphicViewPortClass &, int, void const *, void const *, int, int) {}
void Buffer_Frame_To_Page(int, int, int, int, unsigned char *, GraphicViewPortClass &, int, void const *, int, int) {}
void Buffer_Frame_To_Page(int, int, int, int, unsigned char *, GraphicViewPortClass &, int, void const *, int) {}
void Buffer_Frame_To_Page(int, int, int, int, unsigned char *, GraphicViewPortClass &, int, int) {}
BOOL GetVolumeInformation(char const *, char *, cnc_ulong, cnc_ulong *, cnc_ulong *, cnc_ulong *, char *, cnc_ulong) { return 0; }
HANDLE CreateFile(char const *, cnc_ulong, cnc_ulong, void *, cnc_ulong, cnc_ulong, HANDLE) { return INVALID_HANDLE_VALUE; }
BOOL CloseHandle(HANDLE) { return 1; }
cnc_ulong GetLastError(void) { return 0; }
extern void DLL_Draw_Intercept(int, int, int, int, int, int, ObjectClass const *, DirType, cnc_long, char const *, char);
extern void DLL_Draw_Pip_Intercept(ObjectClass const *, int);
void DLL_Draw_Intercept(int, int, int, int, int, int, ObjectClass const *, DirType, cnc_long, char const *, char) { CNC_Rec_DLLDraw++; }
void DLL_Draw_Pip_Intercept(ObjectClass const *, int) { CNC_Rec_DLLDraw++; }

void * Get_Shape_Header_Data(void * ptr) { return ptr; }
