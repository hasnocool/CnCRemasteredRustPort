#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure STARTUP.CPP reaches: recorders over scripted inputs.
// Translated with the unit (see startupstub.h).
#include "startupstub.h"

StartupStubRecord StubRecord;
cnc_long StubRamFreeValue;
bool StubParseResult;
cnc_long StubDiskFreeValue;
bool StubConfigAvailable;
bool StubAudioResult;
bool StubDDEGameInfo;
int StubVideoResults[8];
int StubVideoResultCount;
int StubVideoResultIndex;
char StubExePath[256];

char RedAlertINI[_MAX_PATH];
NewConfigType NewConfig;
SessionClass Session;
SpecialClass Special;
OptionsClass Options;
IPXClass Ipx;
KeyboardClass * Keyboard;
WWMouseClass * WWMouse;
WinTimerClass * WindowsTimer;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass ModeXBuff;
PaletteClass BlackPalette;
DDEServerClass DDEServer;
AllSurfacesClass AllSurfaces;
unsigned char * _ShapeBuffer;
int ScreenWidth;
int ScreenHeight;
HWND MainWindow;
int ReadyToQuit;
bool RunningAsDLL;
bool RunningFromEditor;
bool SpawnedFromWChat;
bool SoundOn;
int MouseInstalled;
bool BreakoutAllowed;
bool SlowPalette;
bool AllowHardwareBlitFills;
int WindowList[9][2];
void (*Memory_Error)(void);
void (*Memory_Error_Exit)(char * string);

extern "C" {
	char * BigShapeBufferStart;
	char * TheaterShapeBufferStart;
	BOOL UseBigShapeBuffer;
	bool IsTheaterShape;
}

struct StubINIEntry {
	char Section[64];
	char Entry[64];
	char Value[256];
};
static StubINIEntry StubINITable[64];
static int StubINICount;

static void stub_copy(char * dst, char const * src, unsigned size)
{
	unsigned i;
	if (size == 0) {
		return;
	}
	for (i = 0; i + 1 < size; i++) {
		dst[i] = src ? src[i] : 0;
		if (src && src[i] == 0) {
			return;
		}
	}
	dst[size - 1] = 0;
}

void Stub_INI_Clear(void)
{
	StubINICount = 0;
}

void Stub_INI_Set(char const * section, char const * entry, char const * value)
{
	int i;
	for (i = 0; i < StubINICount; i++) {
		if (strcmp(StubINITable[i].Section, section) == 0 && strcmp(StubINITable[i].Entry, entry) == 0) {
			stub_copy(StubINITable[i].Value, value, sizeof(StubINITable[i].Value));
			return;
		}
	}
	if (StubINICount < 64) {
		stub_copy(StubINITable[StubINICount].Section, section, sizeof(StubINITable[0].Section));
		stub_copy(StubINITable[StubINICount].Entry, entry, sizeof(StubINITable[0].Entry));
		stub_copy(StubINITable[StubINICount].Value, value, sizeof(StubINITable[0].Value));
		StubINICount++;
	}
}

static char const * stub_ini_find(char const * section, char const * entry)
{
	int i;
	for (i = 0; i < StubINICount; i++) {
		if (strcmp(StubINITable[i].Section, section) == 0 && strcmp(StubINITable[i].Entry, entry) == 0) {
			return StubINITable[i].Value;
		}
	}
	return NULL;
}

void Stub_SetVideoResults(int const * results, int count)
{
	int i;
	StubVideoResultCount = count < 8 ? count : 8;
	StubVideoResultIndex = 0;
	for (i = 0; i < StubVideoResultCount; i++) {
		StubVideoResults[i] = results[i];
	}
}

void Stub_Reset(void)
{
	memset(&StubRecord, 0, sizeof(StubRecord));
	StubRamFreeValue = 20000000;
	StubParseResult = true;
	StubDiskFreeValue = 20000000;
	StubConfigAvailable = true;
	StubAudioResult = true;
	StubDDEGameInfo = false;
	StubVideoResultCount = 0;
	StubVideoResultIndex = 0;
	strcpy(StubExePath, "C:\\REDALERT.EXE");
	Stub_INI_Clear();
}

void Memory_Error_Handler(void)
{
	StubRecord.GlyphXPrintCalls++;
}

IPXAddressClass::IPXAddressClass(void)
{
	memset(NetworkNumber, 0, sizeof(NetworkNumber));
	memset(NodeAddress, 0, sizeof(NodeAddress));
}

IPXAddressClass::IPXAddressClass(NetNumType net, NetNodeType node)
{
	memcpy(NetworkNumber, net, sizeof(NetworkNumber));
	memcpy(NodeAddress, node, sizeof(NodeAddress));
}

FileClass::FileClass(void)
{
	FileName[0] = 0;
}

RawFileClass::RawFileClass(void)
{
	Available = StubConfigAvailable ? 1 : 0;
}

RawFileClass::RawFileClass(char const * filename)
{
	stub_copy(FileName, filename, sizeof(FileName));
	Available = StubConfigAvailable ? 1 : 0;
}

bool RawFileClass::Is_Available(void)
{
	return Available != 0;
}

INIClass::INIClass(void)
{
}

bool INIClass::Load(RawFileClass & file)
{
	(void)file;
	StubRecord.IniLoads++;
	return true;
}

bool INIClass::Load(FileClass & file)
{
	(void)file;
	StubRecord.IniLoads++;
	return true;
}

bool INIClass::Get_Bool(char const * section, char const * entry, bool defvalue)
{
	char const * value = stub_ini_find(section, entry);
	if (value == NULL) {
		return defvalue;
	}
	return strcmp(value, "true") == 0 || strcmp(value, "1") == 0;
}

int INIClass::Get_Int(char const * section, char const * entry, int defvalue)
{
	char const * value = stub_ini_find(section, entry);
	if (value == NULL) {
		return defvalue;
	}
	return atoi(value);
}

bool INIClass::Get_String(char const * section, char const * entry, char const * defvalue, char * buffer, unsigned size)
{
	char const * value = stub_ini_find(section, entry);
	if (value == NULL) {
		if (buffer && size) {
			stub_copy(buffer, defvalue ? defvalue : "", size);
		}
		return false;
	}
	if (buffer && size) {
		stub_copy(buffer, value, size);
	}
	return true;
}

void INIClass::Put_Bool(char const * section, char const * entry, bool value)
{
	StubRecord.IniPutBools++;
	StubRecord.LastPutBoolValue = value ? 1 : 0;
	stub_copy(StubRecord.LastPutBoolSection, section, sizeof(StubRecord.LastPutBoolSection));
	stub_copy(StubRecord.LastPutBoolEntry, entry, sizeof(StubRecord.LastPutBoolEntry));
	Stub_INI_Set(section, entry, value ? "true" : "false");
}

bool INIClass::Save(RawFileClass & file)
{
	(void)file;
	StubRecord.IniSaves++;
	return true;
}

bool INIClass::Save(FileClass & file)
{
	(void)file;
	StubRecord.IniSaves++;
	return true;
}

KeyboardClass::KeyboardClass(void)
{
	StubRecord.KeyboardNews++;
	IsLibrary = 0;
}

int KeyboardClass::Get(void)
{
	StubRecord.KeyboardGets++;
	return 0;
}

void KeyboardClass::Check(void)
{
	StubRecord.KeyboardChecks++;
	ReadyToQuit = 0;
}

void KeyboardClass::Clear(void)
{
}

WinTimerClass::WinTimerClass(void)
{
	Freq = 0;
	Partial = 0;
}

WinTimerClass::WinTimerClass(int freq, int partial)
{
	StubRecord.TimerNews++;
	Freq = freq;
	Partial = partial;
}

int WinTimerClass::Get_System_Tick_Count(void)
{
	return 0;
}

GraphicBufferClass::GraphicBufferClass(void)
{
	Width = 0;
	Height = 0;
	Flags = 0;
	InitCalls = 0;
	AttachCalls = 0;
	ClearCalls = 0;
	BlitCalls = 0;
}

void GraphicBufferClass::Init(int w, int h, void * buffer, int size, GBC_Enum flags)
{
	(void)buffer;
	(void)size;
	Width = w;
	Height = h;
	Flags = (int)flags;
	InitCalls++;
}

void GraphicBufferClass::Clear(void)
{
	ClearCalls++;
	StubRecord.ClearCalls++;
}

int GraphicBufferClass::Get_Width(void)
{
	return Width;
}

int GraphicBufferClass::Get_Height(void)
{
	return Height;
}

void GraphicBufferClass::Attach(GraphicBufferClass * page, int x, int y, int w, int h)
{
	(void)page;
	(void)x;
	(void)y;
	Width = w;
	Height = h;
	AttachCalls++;
	StubRecord.SeenAttachCalls++;
}

void GraphicBufferClass::Attach_DD_Surface(GraphicBufferClass * page)
{
	(void)page;
	AttachCalls++;
}

void GraphicBufferClass::Blit(GraphicBufferClass & source)
{
	(void)source;
	BlitCalls++;
}

WWMouseClass::WWMouseClass(void)
{
	X = 0;
	Y = 0;
}

WWMouseClass::WWMouseClass(GraphicBufferClass * page, int x, int y)
{
	(void)page;
	StubRecord.MouseNews++;
	X = x;
	Y = y;
}

PaletteClass::PaletteClass(void)
{
	SetCalls = 0;
}

void PaletteClass::Set(void)
{
	SetCalls++;
}

IPXClass::IPXClass(void)
{
	Active = 0;
	Socket = 0;
	SetSocketCalls = 0;
}

int IPXClass::Is_IPX(void)
{
	return Active;
}

void IPXClass::Set_Socket(int socket)
{
	Socket = socket;
	SetSocketCalls++;
	StubRecord.SetSocketCalls++;
}

DDEServerClass::DDEServerClass(void)
{
}

bool DDEServerClass::Get_MPlayer_Game_Info(void)
{
	return StubDDEGameInfo;
}

void MFCD::Free_All(void)
{
	StubRecord.MFCDFreeAllCalls++;
}

AllSurfacesClass::AllSurfacesClass(void)
{
	SurfacesRestored = 0;
}

SessionClass::SessionClass(void)
{
	Type = GAME_NORMAL;
	AllowSolo = 0;
	IsBridge = 0;
}

SpecialClass::SpecialClass(void)
{
	IsFromInstall = 0;
}

OptionsClass::OptionsClass(void)
{
	GameSpeed = 0;
	AdjustCalls = 0;
}

void OptionsClass::Adjust_Variables_For_Resolution(void)
{
	AdjustCalls++;
	StubRecord.OptionsAdjustCalls++;
}

cnc_long Ram_Free(int type)
{
	(void)type;
	StubRecord.RamFreeCalls++;
	return StubRamFreeValue;
}

bool Parse_Command_Line(int argc, char ** argv)
{
	(void)argc;
	(void)argv;
	StubRecord.ParseCalls++;
	return StubParseResult;
}

cnc_long Disk_Space_Available(void)
{
	StubRecord.DiskCalls++;
	return StubDiskFreeValue;
}

void Create_Main_Window(HINSTANCE instance, int command_show, int width, int height)
{
	(void)instance;
	(void)command_show;
	StubRecord.CreateWindowCalls++;
	StubRecord.LastCreateWidth = width;
	StubRecord.LastCreateHeight = height;
}

bool Audio_Init(HWND window, int bits, bool stereo, int rate, int param)
{
	(void)window;
	(void)bits;
	(void)stereo;
	(void)rate;
	(void)param;
	StubRecord.AudioInitCalls++;
	return StubAudioResult;
}

bool Set_Video_Mode(HWND window, int width, int height, int bits)
{
	(void)window;
	(void)bits;
	StubRecord.VideoModeCalls++;
	StubRecord.LastVideoWidth = width;
	StubRecord.LastVideoHeight = height;
	if (StubVideoResultIndex < StubVideoResultCount) {
		int result = StubVideoResults[StubVideoResultIndex];
		StubVideoResultIndex++;
		return result != 0;
	}
	return true;
}

void Check_Use_Compressed_Shapes(void)
{
	StubRecord.CompressedShapesCalls++;
}

bool Read_Private_Config_Struct(FileClass & file, NewConfigType * config)
{
	(void)file;
	(void)config;
	StubRecord.ConfigReadCalls++;
	return true;
}

void Main_Game(int argc, char ** argv)
{
	StubRecord.MainGameCalls++;
	StubRecord.MainGameArgc = argc;
	if (argc > 0 && argv && argv[0]) {
		stub_copy(StubRecord.MainGameArgv0, argv[0], sizeof(StubRecord.MainGameArgv0));
	}
}

void Check_From_WChat(char * file)
{
	(void)file;
	StubRecord.CheckWChatCalls++;
}

void GlyphX_Debug_Print(char const * text)
{
	StubRecord.GlyphXPrintCalls++;
	stub_copy(StubRecord.LastGlyphX, text, sizeof(StubRecord.LastGlyphX));
}

void Sound_End(void)
{
	StubRecord.SoundEndCalls++;
}

void Free_Heaps(void)
{
	StubRecord.FreeHeapsCalls++;
}

void DLL_Shutdown(void)
{
	StubRecord.DLLShutdownCalls++;
}

void Free(void * ptr)
{
	free(ptr);
}

int MessageBox(HWND window, char const * text, char const * caption, unsigned type)
{
	(void)window;
	(void)text;
	(void)caption;
	StubRecord.MessageBoxCalls++;
	StubRecord.LastMessageBoxType = (int)type;
	return 1;
}

int PostMessage(HWND window, unsigned message, WPARAM wparam, LPARAM lparam)
{
	(void)window;
	(void)wparam;
	(void)lparam;
	StubRecord.PostMessageCalls++;
	StubRecord.LastPostMessage = (int)message;
	return 1;
}

unsigned GetModuleFileName(HINSTANCE instance, char * buffer, unsigned size)
{
	(void)instance;
	StubRecord.GetModuleFileNameCalls++;
	stub_copy(StubRecord.ExePathCopy, StubExePath, sizeof(StubRecord.ExePathCopy));
	if (buffer && size) {
		stub_copy(buffer, StubExePath, size);
	}
	return size ? (unsigned)strlen(buffer) : 0;
}

int getch(void)
{
	return 0;
}
