#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure definitions for TIBERIANDAWN/CONQUER.CPP (cnc_conquer_td).
#include "conquer_tdstub.h"
int CNC_Rec_Select = 0;
int CNC_Rec_Unselect = 0;
int CNC_Rec_CenterMap = 0;
int CNC_Rec_FlagRedraw = 0;
int CNC_Rec_OutListAdd = 0;
int CNC_Rec_HelpText = 0;
int CNC_Rec_ThemeStop = 0;
int CNC_Rec_ThemeAI = 0;
int CNC_Rec_QueueAI = 0;
int CNC_Rec_SpeakAI = 0;
int CNC_Rec_RecordWrite = 0;
int CNC_Rec_RecordRead = 0;
int CNC_Rec_PlayMovieGlyphX = 0;
int CNC_Rec_DLLDraw = 0;
int CNC_Rec_GlyphDebug = 0;
int CNC_Rec_MouseErase = 0;
int CNC_Rec_SetTactical = 0;
int CNC_Rec_PrevNext = 0;
int CNC_Rec_PaletteSet = 0;
int CNC_Rec_FadePalette = 0;
int CNC_Rec_Blit = 0;
int CNC_Rec_TextureFill = 0;
int CNC_Rec_DrawLine = 0;
int CNC_Rec_CCDebug = 0;
int CNC_Rec_ShutdownNetwork = 0;
int CNC_Rec_UninitGame = 0;
int CNC_Rec_FreeScen = 0;
int CNC_InitGame_Result = 1;
int CNC_SelectGame_Count = 0;
unsigned char GamePalette[768];
unsigned char BlackPalette[768];
UnitTypeClass CNC_UnitTypeTable[UNIT_COUNT];
BuildingTypeClass CNC_BuildingTypeTable[STRUCT_COUNT];
InfantryTypeClass CNC_InfantryTypeTable[INFANTRY_COUNT];
AircraftTypeClass CNC_AircraftTypeTable[AIRCRAFT_COUNT];
HouseClass CNC_HouseTable[HOUSE_COUNT];
static HouseTypeClass CNC_HouseTypeTable[HOUSE_COUNT];
ObjectVector CurrentObject;
BuildingHeap Buildings;
UnitHeap Units;
InfantryHeap Infantry;
AircraftHeap Aircraft;
AnimHeap Anims;
BulletHeap Bullets;
TrapObjectStruct TrapObject;
RTTIType TrapObjType = RTTI_NONE;
COORDINATE TrapCoord = 0;
ObjectClass * TrapThis = NULL;
EventVector OutList;
CCFileClass RecordFile;
MessageClass Messages;
GPacketStruct GPacket;
int GPacketlen = 0;
IPXAddressClass GAddress;
int GProductID = 0;
DisplayClass Map;
ThemeClass Theme;
OptionsClass Options;
SpecialClass Special;
DDEClass DDEServer;
TcpipManagerClass Winsock;
IPXManagerClass Ipx;
WWMouseClass * WWMouse = NULL;
LogicClass Logic;
ScoreClass Score;
HouseClass * PlayerPtr = NULL;
GraphicBufferClass * LogicPage = NULL;
GraphicBufferClass HidPage;
GraphicBufferClass HiddenPage;
GraphicBufferClass SeenBuff;
GraphicBufferClass SysMemPage;
GraphicBufferClass VisiblePage;
unsigned char * _ShapeBuffer = NULL;
cnc_ulong _ShapeBufferSize = 0;
int WindowList[9][4];
COORDINATE Views[4];
bool RunningAsDLL = false;
int ScenarioInit = 0;
bool GameActive = true;
bool GameInFocus = true;
bool PlayerWins = false;
bool PlayerLoses = false;
bool PlayerRestarts = false;
bool AllowVoice = true;
bool Debug_Flag = false;
bool Debug_Map = false;
bool Debug_Check_Map = false;
bool Debug_Trap_Check_Heap = false;
bool GameStatisticsPacketSent = false;
void * PacketLater = NULL;
bool ConnectionLost = false;
bool SpawnedFromWChat = false;
int TotalLocks = 0;
int DebugColour = 0;
int SampleType = 0;
cnc_ulong Frame = 0;
int SpareTicks = 0;
SpecialDialogType SpecialDialog = SDLG_NONE;
GameType GameToPlay = GAME_NORMAL;
bool PlaybackGame = false;
bool RecordGame = false;
bool SuperRecord = false;
IPXAddressClass MessageAddress;
int MPlayerMax = 0;
int MPlayerColorIdx = 0;
int MPlayerTColors[8];
bool MPlayerObiWan = false;
bool MPlayerGhosts = false;
char MPlayerGameName[80];
bool ModemService = false;
int CommProtocol = COMM_PROTOCOL_MULTI_E_COMP;
int DesiredFrameRate = 0;
cnc_ulong TrapFrame = 0;
bool TrapCheckHeap = false;
cnc_ulong ProcessTicks = 0;
cnc_ulong ProcessFrames = 0;
int EndCountDown = 0;
bool NetOpen = true;
bool NetProtect = false;
char LastMessage[80];
CountDownTimerClass FrameTimer;
CountDownTimerClass ProcessTimer;
MixFileClass * MoviesMix = NULL;
MixFileClass * GeneralMix = NULL;
MixFileClass * ScoreMix = NULL;
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT", "DESERT", "DES"},
	{"JUNGLE", "JUNGLE", "JUN"},
	{"TEMPERATE", "TEMPERAT", "TEM"},
	{"WINTER", "WINTER", "WIN"},
};
char const * const SourceName[SOURCE_COUNT] = {
	"North", "East", "South", "West", "Shipping", "Beach", "Air",
	"Visible", "EnemyBase", "HomeBase", "Ocean",
};
void CNC_ConquerTD_RecReset(void) {
	CNC_Rec_Select = CNC_Rec_Unselect = CNC_Rec_CenterMap = CNC_Rec_FlagRedraw = 0;
	CNC_Rec_OutListAdd = CNC_Rec_HelpText = CNC_Rec_ThemeStop = CNC_Rec_ThemeAI = 0;
	CNC_Rec_QueueAI = CNC_Rec_SpeakAI = CNC_Rec_RecordWrite = CNC_Rec_RecordRead = 0;
	CNC_Rec_PlayMovieGlyphX = CNC_Rec_DLLDraw = CNC_Rec_GlyphDebug = CNC_Rec_MouseErase = 0;
	CNC_Rec_SetTactical = CNC_Rec_PrevNext = CNC_Rec_PaletteSet = CNC_Rec_FadePalette = 0;
	CNC_Rec_Blit = CNC_Rec_TextureFill = CNC_Rec_DrawLine = CNC_Rec_CCDebug = 0;
	CNC_Rec_ShutdownNetwork = CNC_Rec_UninitGame = CNC_Rec_FreeScen = 0;
}
void CNC_ConquerTD_TablesInit(void) {
	for (int i = 0; i < UNIT_COUNT; i++) { CNC_UnitTypeTable[i].IType = i; CNC_UnitTypeTable[i].IRTTI = RTTI_UNITTYPE; CNC_UnitTypeTable[i].Type = (UnitType)i; }
	for (int i = 0; i < STRUCT_COUNT; i++) { CNC_BuildingTypeTable[i].IType = i; CNC_BuildingTypeTable[i].IRTTI = RTTI_BUILDINGTYPE; CNC_BuildingTypeTable[i].Type = (StructType)i; }
	for (int i = 0; i < INFANTRY_COUNT; i++) { CNC_InfantryTypeTable[i].IType = i; CNC_InfantryTypeTable[i].IRTTI = RTTI_INFANTRYTYPE; CNC_InfantryTypeTable[i].Type = (InfantryType)i; }
	for (int i = 0; i < AIRCRAFT_COUNT; i++) { CNC_AircraftTypeTable[i].IType = i; CNC_AircraftTypeTable[i].IRTTI = RTTI_AIRCRAFTTYPE; CNC_AircraftTypeTable[i].Type = (AircraftType)i; }
	for (int i = 0; i < HOUSE_COUNT; i++) { CNC_HouseTypeTable[i].House = (HousesType)(i + HOUSE_FIRST); CNC_HouseTable[i].Class = &CNC_HouseTypeTable[i]; }
}
void CNC_ConquerTD_Units_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Units.P[idx] = (UnitClass *)p; if (idx >= Units.ActiveCount) Units.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Infantry_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Infantry.P[idx] = (InfantryClass *)p; if (idx >= Infantry.ActiveCount) Infantry.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Aircraft_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Aircraft.P[idx] = (AircraftClass *)p; if (idx >= Aircraft.ActiveCount) Aircraft.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Buildings_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Buildings.P[idx] = (BuildingClass *)p; if (idx >= Buildings.ActiveCount) Buildings.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Anims_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Anims.P[idx] = (AnimClass *)p; if (idx >= Anims.ActiveCount) Anims.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Bullets_Set(int idx, void * p) { if (idx >= 0 && idx < 64) { Bullets.P[idx] = (BulletClass *)p; if (idx >= Bullets.ActiveCount) Bullets.ActiveCount = idx + 1; } }
void CNC_ConquerTD_Current_Add(void * p) { CurrentObject.Add((ObjectClass *)p); }
void CNC_ConquerTD_Current_Clear(void) { CurrentObject.N = 0; }
void CNC_ConquerTD_OutList_Clear(void) { OutList.N = 0; }
HouseClass * HouseClass::As_Pointer(HousesType h) {
	int idx = (int)h - (int)HOUSE_FIRST;
	if (idx < 0 || idx >= HOUSE_COUNT) return NULL;
	return &CNC_HouseTable[idx];
}
ObjectClass * As_Object(TARGET target) {
	for (int i = 0; i < CurrentObject.Count(); i++) if (CurrentObject[i]->TargetValue == target) return CurrentObject[i];
	for (int i = 0; i < Units.Count(); i++) if (Units.Ptr(i) && Units.Ptr(i)->TargetValue == target) return Units.Ptr(i);
	for (int i = 0; i < Infantry.Count(); i++) if (Infantry.Ptr(i) && Infantry.Ptr(i)->TargetValue == target) return Infantry.Ptr(i);
	for (int i = 0; i < Aircraft.Count(); i++) if (Aircraft.Ptr(i) && Aircraft.Ptr(i)->TargetValue == target) return Aircraft.Ptr(i);
	for (int i = 0; i < Buildings.Count(); i++) if (Buildings.Ptr(i) && Buildings.Ptr(i)->TargetValue == target) return Buildings.Ptr(i);
	for (int i = 0; i < Anims.Count(); i++) if (Anims.Ptr(i) && Anims.Ptr(i)->TargetValue == target) return Anims.Ptr(i);
	for (int i = 0; i < Bullets.Count(); i++) if (Bullets.Ptr(i) && Bullets.Ptr(i)->TargetValue == target) return Bullets.Ptr(i);
	return NULL;
}
bool Init_Game(int, char **) { return CNC_InitGame_Result != 0; }
bool Select_Game(bool) { if (CNC_SelectGame_Count > 0) { CNC_SelectGame_Count--; return true; } return false; }
void CCDebugString(char const *) { CNC_Rec_CCDebug++; }
void Fade_Palette_To(unsigned char *, int, void *) { CNC_Rec_FadePalette++; }
void Hide_Mouse(void) {}
void Show_Mouse(void) {}
void Register_Game_Start_Time(void) {}
void Register_Game_End_Time(void) {}
void Send_Statistics_Packet(void) {}
void Special_Dialog(void) {}
bool Surrender_Dialog(void) { return false; }
void Queue_Options(void) {}
void Shutdown_Network(void) { CNC_Rec_ShutdownNetwork++; }
void Free_Scenario_Descriptions(void) { CNC_Rec_FreeScen++; }
void Uninit_Game(void) { CNC_Rec_UninitGame++; }
void Speak_AI(void) { CNC_Rec_SpeakAI++; }
void Queue_AI(void) { CNC_Rec_QueueAI++; }
void Do_Win(void) {}
void Do_Lose(void) {}
void Do_Restart(void) {}
void Check_For_Focus_Loss(void) {}
void Reallocate_Big_Shape_Buffer(void) {}
char const * Text_String(int) { return ""; }
void GlyphX_Debug_Print(char const *) { CNC_Rec_GlyphDebug++; }
void Play_Movie_GlyphX(char const *, ThemeType) { CNC_Rec_PlayMovieGlyphX++; }
bool Spawn_WChat(bool) { return false; }
int Get_Build_Frame_Width(void const *) { return 0; }
int Get_Build_Frame_Height(void const *) { return 0; }
int Get_Build_Frame_Count(void const *) { return 0; }
cnc_ulong Build_Frame(void const *, int, void *) { return 0; }
int Get_Last_Frame_Length(void) { return 0; }
int Get_Key(void) { return 0; }
void Mono_Printf(char const *, ...) {}
void Set_Palette(unsigned char *) { CNC_Rec_PaletteSet++; }
void Wait_Vert_Blank(void) {}
void Destroy_Connection(int, int) {}
unsigned short Compute_Name_CRC(char const *) { return 0; }
int MPlayerID_To_ColorIndex(int) { return 0; }
void Process_Global_Packet(GPacketStruct *, IPXAddressClass *) {}
void Computer_Message(void) {}
int IRandom(int, int) { return 0; }
bool Get_Mouse_State(void) { return false; }
void DLL_Draw_Intercept(int, int, int, int, int, int, ObjectClass *, char const *, char, int) { CNC_Rec_DLLDraw++; }
void DLL_Draw_Pip_Intercept(ObjectClass const *, int) { CNC_Rec_DLLDraw++; }
void DLL_Draw_Line_Intercept(int, int, int, int, unsigned char, int) { CNC_Rec_DLLDraw++; }
BOOL GetVolumeInformation(char const *, char *, cnc_ulong, cnc_ulong *, cnc_ulong *, cnc_ulong *, char *, cnc_ulong) { return 0; }
HANDLE CreateFile(char const *, cnc_ulong, cnc_ulong, void *, cnc_ulong, cnc_ulong, HANDLE) { return INVALID_HANDLE_VALUE; }
BOOL CloseHandle(HANDLE) { return 1; }
cnc_ulong GetLastError(void) { return 0; }
void * Get_Shape_Header_Data(void * ptr) { return ptr; }
void Buffer_Frame_To_Page(int, int, int, int, char *, GraphicViewPortClass &, int, void const *, void const *, int, int) {}
void Buffer_Frame_To_Page(int, int, int, int, char *, GraphicViewPortClass &, int, void const *, int, int) {}
void Buffer_Frame_To_Page(int, int, int, int, char *, GraphicViewPortClass &, int, void const *, int) {}
void Buffer_Frame_To_Page(int, int, int, int, char *, GraphicViewPortClass &, int, int) {}
