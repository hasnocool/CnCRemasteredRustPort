#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#include "initstub.h"


/* Recorder storage and closure globals (see initstub.h). */
InitStubRecord StubRecord;

void Stub_ResetRecord(void)
{
	StubRecord.MFCDNews = 0;
	StubRecord.MFCDCache = 0;
	StubRecord.ThemeQueue = 0;
	StubRecord.ThemeFade = 0;
	StubRecord.MsgBox = 0;
	StubRecord.PlayMovie = 0;
	StubRecord.HeapSet = 0;
	StubRecord.HeapClear = 0;
	StubRecord.CCPtrSet = 0;
	StubRecord.InitHeap = 0;
	StubRecord.OneTime = 0;
	StubRecord.ForceCD = 0;
	StubRecord.LastMovie = -1;
	StubRecord.LastTheme = -999;
	StubRecord.LastMsg1 = 0;
	StubRecord.LastMsg2 = 0;
	StubRecord.LastMsg3 = 0;
	StubRecord.LastHeapSize = 0;
	StubRecord.SetSocketCount = 0;
	StubRecord.LastSocket = 0;
	StubRecord.EmergencyExitCount = 0;
	StubRecord.ProgEndCount = 0;
	StubRecord.MessageBoxResult = 0;
	StubRecord.MainMenuResult = 6;
	StubRecord.DifficultyResult = 2;
	StubRecord.ForceCDResult = 1;
	StubRecord.AftermathInstalled = false;
	StubRecord.CounterstrikeInstalled = false;
	StubRecord.WinsockInitResult = false;
	StubRecord.DDEInfo = false;
	StubRecord.LoadOptionsResult = false;
	StubRecord.StartScenarioResult = true;
	StubRecord.ExpansionDialogResult = false;
	StubRecord.InitNetworkResult = false;
	StubRecord.RemoteConnectResult = false;
	StubRecord.RegInstalled = false;
	StubRecord.RegValue = 0;
}

/* CRC.CPP:58-67 / 88-130, shipped bodies. */
void CRCEngine::operator() (char datum)
{
	StagingBuffer.Buffer[Index++] = datum;
	if (Index == sizeof(cnc_long)) {
		CRC = Value();
		StagingBuffer.Composite = 0;
		Index = 0;
	}
}

cnc_long CRCEngine::operator() (void const * buffer, int length)
{
	if (buffer != NULL && length > 0) {
		char const * dataptr = (char const *)buffer;
		int bytes_left = length;
		while (bytes_left && Buffer_Needs_Data()) {
			operator()(*dataptr);
			dataptr++;
			bytes_left--;
		}
		while (bytes_left >= (int)sizeof(cnc_long)) {
			cnc_long composite = *(cnc_long const *)dataptr;
			CRC = (cnc_long)Init_Lrotl((unsigned int)CRC, 1) + composite;
			dataptr += sizeof(cnc_long);
			bytes_left -= (int)sizeof(cnc_long);
		}
		while (bytes_left > 0) {
			operator()(*dataptr);
			dataptr++;
			bytes_left--;
		}
	}
	return(Value());
}

RemapControlType ColorRemaps[PCOLOR_COUNT];
RemapControlType GreyScheme;
RemapControlType MetalScheme;
PaletteClass CCPalette;
PaletteClass WhitePalette;
PaletteClass BlackPalette;
PaletteClass GamePalette;
PaletteClass OriginalPalette;
unsigned char CurrentPalette[768];
GraphicBufferClass HidPage;
GraphicBufferClass SeenPage;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
int SeenBuff = 0;
int ScreenHeight = 400;
int CurrentCD = 0;
Buffer * TheaterBuffer = NULL;
void * SpeechBuffer[2];
VoxType SpeechRecord[2];
char const * TutorialText[225];
char const * SystemStrings = NULL;
char const * DebugStrings = NULL;
char const * NameOverride[25];
int NameIDOverride[25];
INIClass RuleINI;
INIClass AftermathINI;
PKey FastKey;
PKey SlowKey;
MFCD * MainMix = NULL;
MFCD * ConquerMix = NULL;
MFCD * GeneralMix = NULL;
MFCD * MoviesMix = NULL;
MFCD * ScoreMix = NULL;
ThemeClass Theme;
SpecialClass Special;
RulesClass Rule;
GameOptionsClass Options;
IPXAddressClass PlanetWestwoodIPAddress;
bool PlanetWestwoodIsHost = false;
SessionClass Session;
ScenarioClass Scen;
DisplayClass Map;
LogicClass Logic;
DoListStub DoList;
DoListStub OutList;
DDEClass DDEServer;
WinsockClass Winsock;
IpxClass Ipx;
WWKeyboardClass StubKeyboard;
WWKeyboardClass * Keyboard = &StubKeyboard;
RemapControlType * GadgetClass::SchemePtr = NULL;
ChronalVortexClass ChronalVortex;
HeapStub HouseTypes, BuildingTypes, AircraftTypes, InfantryTypes,
	BulletTypes, AnimTypes, UnitTypes, VesselTypes, TemplateTypes,
	TerrainTypes, OverlayTypes, SmudgeTypes;
HeapStub Aircraft, Anims, Buildings, Bullets, Factories, Houses,
	Infantry, Overlays, Smudges, Teams, TeamTypes, Templates, Terrains,
	Triggers, TriggerTypes, Vessels, Units;
StubRandomClass CryptRandom;
bool GameActive = false;
bool Debug_Map = false;
bool Debug_Unshroud = false;
bool Debug_Flag = false;
bool Debug_Quiet = false;
bool Debug_Playtest = false;
bool RunningAsDLL = false;
bool RunningFromEditor = false;
bool MouseInstalled = true;
int Frame = 0;
bool PlayerWins = false;
bool PlayerLoses = false;
bool IsTanyaDead = false;
bool SaveTanya = false;
int BuildLevel = 0;
cnc_long Seed = 0;
unsigned short CustomSeed = 0;
HousesType Whom = HOUSE_GOOD;
bool AntsEnabled = false;
bool NewUnitsEnabled = false;
bool SecretUnitsEnabled = false;
bool bAftermathMultiplayer = false;
int RequiredCD = 0;
bool ScoresPresent = false;
int SampleType = 0;
bool SpawnedFromWChat = false;
char const * Metal12FontPtr = NULL;
char const * MapFontPtr = NULL;
char const * Font6Ptr = NULL;
char const * GradFont6Ptr = NULL;
char const * EditorFont = NULL;
char const * Font8Ptr = NULL;
char * FontPtr = NULL;
char const * Font3Ptr = NULL;
char const * ScoreFontPtr = NULL;
char const * FontLEDPtr = NULL;
char const * VCRFontPtr = NULL;
char const * TypeFontPtr = NULL;
HWND MainWindow = NULL;
int ShowCommand = 1;
HKEY HKEY_LOCAL_MACHINE = (HKEY)(intptr_t)0x80000002;

char const * CDFileClass::Get_Search_Path(int index)
{
	(void)index;
	return NULL;
}
int CCFileClass::Set_Search_Drives(char const * drives)
{
	(void)drives;
	return 0;
}
bool CCFileClass::Is_There_Search_Drives(void)
{
	return false;
}

/* CONST.CPP:42-76 / 838-845 (shipped, CHEAT_KEYS off so no private key). */
unsigned int const PlayCodes[] = {
	0xE0792D6D, 0x90046ECF, 0xC3EE9A26, 0xED382178, 0L
};
unsigned int const CheatCodes[] = {
	0xA0E2AB53, 0x00532693, 0x7DDFF824, 0x2CB5CF01, 0xB5B63531,
	0xDFABC23A, 0x52B19A22, 0xBE79088C, 0xB216AE7E, 0x0E07B213, 0L
};
unsigned int const EditorCodes[] = {
	0xA2C09326, 0x1F944BB3, 0xDE07154D, 0x0E07B213, 0x16B170B1, 0L
};
char const Keys[] =
"[PublicKey]\n"
"1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n"
"\n";

WWMessageBoxClass & WWMessageBox(void)
{
	static WWMessageBoxClass box;
	return box;
}

void GetSystemTime(SYSTEMTIME * t)
{
	if (!t) return;
	t->wYear = 2020;
	t->wMonth = 1;
	t->wDayOfWeek = 4;
	t->wDay = 2;
	t->wHour = 3;
	t->wMinute = 4;
	t->wSecond = 5;
	t->wMilliseconds = 6;
}

int SetForegroundWindow(HWND hwnd) { (void)hwnd; return 1; }
int ShowWindow(HWND hwnd, int cmd) { (void)hwnd; (void)cmd; return 1; }
int ShowCursor(bool show) { (void)show; return 1; }
HANDLE FindFirstFile(char const * path, WIN32_FIND_DATA * data)
{
	(void)path; (void)data;
	return INVALID_HANDLE_VALUE;
}
int FindNextFile(HANDLE handle, WIN32_FIND_DATA * data)
{
	(void)handle; (void)data;
	return 0;
}
int FindClose(HANDLE handle) { (void)handle; return 1; }
cnc_long RegOpenKeyEx(HKEY key, char const * subkey, DWORD options, DWORD sam, HKEY * result)
{
	(void)key; (void)subkey; (void)options; (void)sam;
	if (!StubRecord.RegInstalled) return 1;
	if (result) *result = (HKEY)(intptr_t)1;
	return 0;
}
cnc_long RegQueryValueEx(HKEY key, char const * name, DWORD * reserved, DWORD * type, LPBYTE data, DWORD * size)
{
	(void)key; (void)name; (void)reserved; (void)type;
	if (!StubRecord.RegInstalled) return 1;
	if (data && size && *size >= sizeof(DWORD)) *(DWORD *)data = StubRecord.RegValue;
	return 0;
}
cnc_long RegCloseKey(HKEY key) { (void)key; return 0; }

void Hide_Mouse(void) {}
void Show_Mouse(void) {}
void Call_Back(void) {}
void Set_Logic_Page(int page) { (void)page; }
void Load_Title_Screen(char const * name, GraphicBufferClass * page, unsigned char * palette)
{
	(void)name; (void)page; (void)palette;
}
void Load_Picture(char const * name, GraphicBufferClass & dest, GraphicBufferClass & src, PaletteClass * palette, int mode)
{
	(void)name; (void)dest; (void)src; (void)palette; (void)mode;
}
void Fancy_Text_Print(int text, int x, int y, RemapControlType * scheme, int color, int flags)
{
	(void)text; (void)x; (void)y; (void)scheme; (void)color; (void)flags;
}
void Set_Font(char const * font) { (void)font; }
void Set_Shape_Buffer(unsigned char * buffer, cnc_long size) { (void)buffer; (void)size; }
void Play_Movie(VQType movie, ThemeType theme, bool captions)
{
	(void)captions;
	StubRecord.PlayMovie++;
	StubRecord.LastMovie = (int)movie;
	StubRecord.LastTheme = (int)theme;
}
int Main_Menu(int timeout) { (void)timeout; return StubRecord.MainMenuResult; }
bool Force_CD_Available(int cd) { (void)cd; StubRecord.ForceCD++; return StubRecord.ForceCDResult != 0; }
bool Is_Aftermath_Installed(void) { return StubRecord.AftermathInstalled; }
bool Is_Counterstrike_Installed(void) { return StubRecord.CounterstrikeInstalled; }
bool Expansion_Dialog(bool counterstrike) { (void)counterstrike; return StubRecord.ExpansionDialogResult; }
int Fetch_Difficulty(void) { return StubRecord.DifficultyResult; }
int Fetch_Difficulty(bool after) { (void)after; return StubRecord.DifficultyResult; }
void Choose_Side(void) {}
bool Start_Scenario(char const * name) { (void)name; return StubRecord.StartScenarioResult; }
GameType Select_MPlayer_Game(void) { return GAME_NORMAL; }
bool Init_Network(void) { return StubRecord.InitNetworkResult; }
bool Remote_Connect(void) { return StubRecord.RemoteConnectResult; }
bool Server_Remote_Connect(void) { return StubRecord.RemoteConnectResult; }
bool Client_Remote_Connect(void) { return StubRecord.RemoteConnectResult; }
void Read_Game_Options(char const * name) { (void)name; }
void Emergency_Exit(int code) { (void)code; StubRecord.EmergencyExitCount++; }
void Prog_End(char const * message, bool exitflag) { (void)message; (void)exitflag; StubRecord.ProgEndCount++; }
char const * Language_Name(char const * name) { return name; }
int Lepton_To_Pixel(int lepton) { return lepton; }
int Get_Mouse_State(void) { return 0; }
void Set_Mouse_Cursor(int x, int y, void const * shape) { (void)x; (void)y; (void)shape; }
void const * Extract_Shape(void const * shapes, int index) { (void)index; return shapes; }
void WWDebugString(char const * text) { (void)text; }
void Check_From_WChat(void * info) { (void)info; }
int NewMaxAheadFrame1 = 0;
int NewMaxAheadFrame2 = 0;
bool Server = false;

/* CONQUER.CPP:5614-5625, ENGLISH spelling. */
char const * Game_Registry_Key(void)
{
	static char szKey[] = "SOFTWARE\\Westwood\\Red Alert Windows 95 Edition";
	return szKey;
}

/* Extern globals INIT.CPP declares (defined by the game binary). */
int UnitBuildPenalty = 0;
extern "C" cnc_long RandNumb = 0;
