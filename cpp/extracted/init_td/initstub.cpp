#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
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
unsigned char *CCPalette = NULL;
unsigned char *WhitePalette = NULL;
unsigned char *BlackPalette = NULL;
unsigned char *GamePalette = NULL;
unsigned char *OriginalPalette = NULL;
unsigned char *Palette = CurrentPalette;
unsigned char CurrentPalette[768];
GraphicBufferClass HidPage;
GraphicBufferClass SeenPage;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicBufferClass SeenBuff;
GraphicBufferClass SysMemPage;
int ScreenHeight = 400;
int CurrentCD = 0;
Buffer * TheaterBuffer = NULL;
void * SpeechBuffer = NULL;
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
MixFileClass * MainMix = NULL;
MixFileClass * ConquerMix = NULL;
MixFileClass * GeneralMix = NULL;
MixFileClass * MoviesMix = NULL;
MixFileClass * ScoreMix = NULL;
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
WWKeyboardClass Kbd;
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
void const * Metal12FontPtr = NULL;
void const * MapFontPtr = NULL;
void const * Font6Ptr = NULL;
void const * GradFont6Ptr = NULL;
void const * EditorFont = NULL;
void const * Font8Ptr = NULL;
char * FontPtr = NULL;
void const * Font3Ptr = NULL;
void const * ScoreFontPtr = NULL;
void const * FontLEDPtr = NULL;
void const * VCRFontPtr = NULL;
void const * TypeFontPtr = NULL;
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
void Check_From_WChat(char * info) { (void)info; }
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

/* ---- TD additions ---- */
void *operator new(size_t size, int flags)
{
	void *p = malloc(size);
	if (p && (flags & MEM_CLEAR)) {
		memset(p, 0, size);
	}
	return(p);
}
void *operator new[](size_t size, int flags)
{
	return(operator new(size, flags));
}
CCFileClass RecordFile;
AllSurfacesStub AllSurfaces;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_NONE;
ScenarioDirType ScenDir = SCEN_DIR_NONE;
unsigned Scenario = 0;
char ScenarioName[512];
GameType GameToPlay = GAME_NORMAL;
ModemGameType ModemGameToPlay = MODEM_NULL_HOST;
CommProtocolType CommProtocol = COMM_PROTOCOL_SINGLE_NO_COMP;
int PlaybackGame = 0;
int RecordGame = 0;
int AllowAttract = 0;
cnc_ulong FrameSendRate = 0;
cnc_ulong MPlayerMaxAhead = 0;
char VersionText[16];
void const * Green12FontPtr = NULL;
void const * Green12GradFontPtr = NULL;
char MPlayerName[MPLAYER_NAME_MAX];
int MPlayerGColors[6];
int MPlayerTColors[6];
int MPlayerMax = 0;
int MPlayerPrefColor = 0;
int MPlayerColorIdx = 0;
HousesType MPlayerHouse = HOUSE_NONE;
unsigned char MPlayerLocalID = 0;
int MPlayerCount = 0;
int MPlayerBases = 0;
int MPlayerCredits = 0;
int MPlayerTiberium = 0;
int MPlayerGoodies = 0;
int MPlayerGhosts = 0;
int MPlayerSolo = 0;
int MPlayerUnitCount = 0;
int MPlayerCountMin[2];
int MPlayerCountMax[2];
unsigned char MPlayerID[MAX_PLAYERS];
HousesType MPlayerHouses[MAX_PLAYERS];
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
char MPlayerGameName[MPLAYER_NAME_MAX];
int MPlayerBlitz = 0;
int MPlayerObiWan = 0;
MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
int MPlayerGamesPlayed = 0;
int MPlayerNumScores = 0;
int MPlayerWinner = 0;
int MPlayerCurGame = 0;

static void const * StubMixRetrieve(char const * name)
{
	static unsigned char pool[64][16];
	static int next = 0;
	(void)name;
	void const * r = pool[next & 63];
	next++;
	return(r);
}
void const * MixFileClass::Retrieve(char const * name) { return(StubMixRetrieve(name)); }
void CCDebugString(char const * text) { (void)text; }
void Set_Palette(unsigned char * palette) { (void)palette; }
void Fade_Palette_To(unsigned char * palette, int fade, void (*callback)(void))
{
	(void)palette; (void)fade; (void)callback;
}
void Blit_Hid_Page_To_Seen_Buff(void) {}
void Clear_KeyBuffer(void) {}
cnc_long Load_Uncompress(CCFileClass file, GraphicBufferClass & uncomp_buff, GraphicBufferClass & dest_buff, void * reserved_data)
{
	(void)file; (void)uncomp_buff; (void)dest_buff; (void)reserved_data;
	return(0);
}
void *Load_Alloc_Data(CCFileClass file) { (void)file; return(malloc(64)); }
void *Load_Alloc_Data(RAMFileClass file) { (void)file; return(malloc(64)); }
void *Load_Alloc_Data(RawFileClass file) { (void)file; return(malloc(64)); }
void *Load_Alloc_Data(CDFileClass file) { (void)file; return(malloc(64)); }
void Play_Movie(char const * name, ThemeType theme, bool captions)
{
	(void)name; (void)theme; (void)captions;
	StubRecord.PlayMovie++;
}
void Set_Scenario_Name(char * name, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	(void)scenario; (void)player; (void)dir; (void)var;
	if (name) {
		strncpy(ScenarioName, name, sizeof(ScenarioName) - 1);
		ScenarioName[sizeof(ScenarioName) - 1] = 0;
	}
}
void Set_Logic_Page(GraphicBufferClass & page) { (void)page; }

void MixFileClass::Cache(char const * name) { (void)name; StubRecord.MFCDCache++; }
void Play_Movie(char const * name) { (void)name; StubRecord.PlayMovie++; }
cnc_ulong timeGetTime(void) { return(0); }
void Wait_Vert_Blank(void) {}
void WWDOS_Shutdown(void) {}
void Read_Scenario_Descriptions(void) {}
void Read_MultiPlayer_Settings(void) {}
void Fancy_Text_Print(char const * fmt, int x, int y, unsigned fore, unsigned back, int flags, ...)
{
	(void)fmt; (void)x; (void)y; (void)fore; (void)back; (void)flags;
}
WWMouseStub * WWMouse = NULL;
CELL Waypoint[WAYPT_COUNT];
unsigned char * _ShapeBuffer = NULL;
int _ShapeBufferSize = 0;
int ScenarioInit = 0;
int SuperRecord = 0;
bool NetStealth = false;
int ProcessTicks = 0;
int ProcessFrames = 0;

bool AreThingiesEnabled = false;
bool GameInFocus = false;
bool BreakoutAllowed = false;
int DesiredFrameRate = 0;
int CarryOverMoney = 0;
bool IsV107 = false;
int IsBridge = 0;
bool NetProtect = false;
bool MMXAvailable = false;
IPXAddressClass BridgeNet;
MessageListStub Messages;
bool Key_Down(int key) { (void)key; return(false); }
HANDLE LoadLibrary(char const * name) { (void)name; return(NULL); }
void Mono_Clear_Screen(void) {}
bool MonoClass::Is_Enabled(void) { return(false); }
void MonoClass::Enable(void) {}
void GlobalMemoryStatus(MEMORYSTATUS * status)
{
	if (status) {
		status->dwLength = sizeof(MEMORYSTATUS);
		status->dwMemoryLoad = 0;
		status->dwTotalPhys = 64 * 1024 * 1024;
		status->dwAvailPhys = status->dwTotalPhys;
		status->dwTotalPageFile = 0;
		status->dwAvailPageFile = 0;
		status->dwTotalVirtual = 0;
		status->dwAvailVirtual = 0;
		status->dwAvailExtendedVirtual = 0;
	}
}
void MixFileClass::Free_All(void) {}
int CCFileClass::Clear_Search_Drives(void) { return(0); }

extern "C" cnc_long Calculate_CRC(void * buffer, cnc_long len)
{
	CRCEngine crc;
	unsigned char *p = (unsigned char *)buffer;
	for (cnc_long i = 0; i < len; i++) {
		crc((char)p[i]);
	}
	return(crc());
}

int SimRandIndex = 0;
