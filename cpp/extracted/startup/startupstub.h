#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `REDALERT/STARTUP.CPP` needs from the game object model.
//
// `STARTUP.CPP` includes `function.h`, `ccdde.h` and `ipx95.h`. Measured
// with `tools/measure_units.py --defines shipped` (ENGLISH;WIN32): 323 own
// live lines reaching FileClass, INIClass, IPXAddressClass, KeyboardClass,
// RawFileClass, WWMouseClass and WinTimerClass. This stub supplies exactly
// the names the live WIN32 lines reach; compiled-out branches (non-WIN32,
// TEN/MPATH, WOLAPI_INTEGRATION, MPEGMOVIE, MCIMPEG, `#if (0)` blocks)
// contribute nothing.
//
// The stub classes are recorders over scripted inputs: Ram_Free,
// Parse_Command_Line, Disk_Space_Available, video-mode results, the INI
// table and the DDE flag are harness-set globals; every other entry point
// counts calls into `StubRecord`. `startupstub.cpp` is translated with the
// unit, so both halves of the differential harness run the same closure.
//
// Shipped values pinned here (asserted by tools/prepare_startup.py):
// INIT_FREE_DISK_SPACE 8388608, CONFIG_FILE_NAME "REDALERT.INI"
// (DEFINES.H); TEXT_* strings (LANGUAGE.H); WINDOW_EDITOR 5, the sixth
// WindowNumberType enumerator (DEFINES.H:3013-3023); GameType order
// (SESSION.H:117-127); MEM_NORMAL 0 (WWALLOC.H:33).
#ifndef STARTUPSTUB_H
#define STARTUPSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif

#define _MAX_PATH 260
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define MAX_PATH 260

#define DLL_PROCESS_DETACH 0
#define DLL_PROCESS_ATTACH 1
#define DLL_THREAD_ATTACH 2
#define DLL_THREAD_DETACH 3

#define WM_DESTROY 0x0002
#define SW_HIDE 0
#define MB_OK 0x0000
#define MB_YESNO 0x0004
#define MB_ICONSTOP 0x0010
#define MB_ICONEXCLAMATION 0x0030
#define MB_ICONQUESTION 0x0020
#define IDOK 1
#define IDYES 6
#define IDNO 7
#define ERROR_SUCCESS 0

#define MEM_NORMAL 0
#define INIT_FREE_DISK_SPACE 8388608
#define CONFIG_FILE_NAME "REDALERT.INI"
#define TEXT_NO_RAM "Insufficient RAM available.\n"
#define TEXT_VIDEO_ERROR "Error - Unable to set the video mode."
#define TEXT_SHORT_TITLE "Red Alert"
#define TEXT_SETUP_FIRST "Run SETUP program first.\n"

#define WINDOW_EDITOR 5
#define WINDOWWIDTH 0
#define WINDOWHEIGHT 1

typedef enum GBCEnum {
	GBC_SYSTEMMEMORY = 0,
	GBC_VIDEOMEM = 1,
	GBC_VISIBLE = 2
} GBC_Enum;

typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

class IPXAddressClass {
	public:
		IPXAddressClass(void);
		IPXAddressClass(NetNumType net, NetNodeType node);
		unsigned char NetworkNumber[4];
		unsigned char NodeAddress[6];
};

typedef struct NewConfigType {
	int DigitCard;
	int Port;
	int IRQ;
	int DMA;
	int BitsPerSample;
	int Reverse;
	int Speed;
} NewConfigType;

class FileClass {
	public:
		FileClass(void);
		char FileName[260];
};

class RawFileClass : public FileClass {
	public:
		RawFileClass(void);
		RawFileClass(char const * filename);
		bool Is_Available(void);
		int Available;
};

class INIClass {
	public:
		INIClass(void);
		bool Load(RawFileClass & file);
		bool Load(FileClass & file);
		bool Get_Bool(char const * section, char const * entry, bool defvalue);
		int Get_Int(char const * section, char const * entry, int defvalue);
		bool Get_String(char const * section, char const * entry, char const * defvalue, char * buffer, unsigned size);
		void Put_Bool(char const * section, char const * entry, bool value);
		bool Save(RawFileClass & file);
		bool Save(FileClass & file);
};

class KeyboardClass {
	public:
		KeyboardClass(void);
		int Get(void);
		void Check(void);
		void Clear(void);
		int IsLibrary;
};

class WinTimerClass {
	public:
		WinTimerClass(void);
		WinTimerClass(int freq, int partial);
		int Get_System_Tick_Count(void);
		int Freq;
		int Partial;
};

class GraphicBufferClass {
	public:
		GraphicBufferClass(void);
		void Init(int w, int h, void * buffer, int size, GBC_Enum flags);
		void Clear(void);
		int Get_Width(void);
		int Get_Height(void);
		void Attach(GraphicBufferClass * page, int x, int y, int w, int h);
		void Attach_DD_Surface(GraphicBufferClass * page);
		void Blit(GraphicBufferClass & source);
		int Width;
		int Height;
		int Flags;
		int InitCalls;
		int AttachCalls;
		int ClearCalls;
		int BlitCalls;
};

class WWMouseClass {
	public:
		WWMouseClass(void);
		WWMouseClass(GraphicBufferClass * page, int x, int y);
		int X;
		int Y;
};

class PaletteClass {
	public:
		PaletteClass(void);
		void Set(void);
		int SetCalls;
};

class IPXClass {
	public:
		IPXClass(void);
		int Is_IPX(void);
		void Set_Socket(int socket);
		int Active;
		int Socket;
		int SetSocketCalls;
};

class DDEServerClass {
	public:
		DDEServerClass(void);
		bool Get_MPlayer_Game_Info(void);
};

class MFCD {
	public:
		static void Free_All(void);
};

class AllSurfacesClass {
	public:
		AllSurfacesClass(void);
		int SurfacesRestored;
};

class SessionClass {
	public:
		SessionClass(void);
		GameType Type;
		int AllowSolo;
		int IsBridge;
		IPXAddressClass BridgeNet;
};

class SpecialClass {
	public:
		SpecialClass(void);
		int IsFromInstall;
};

class OptionsClass {
	public:
		OptionsClass(void);
		void Adjust_Variables_For_Resolution(void);
		int GameSpeed;
		int AdjustCalls;
};

extern char RedAlertINI[_MAX_PATH];
extern NewConfigType NewConfig;
extern SessionClass Session;
extern SpecialClass Special;
extern OptionsClass Options;
extern IPXClass Ipx;
extern KeyboardClass * Keyboard;
extern WWMouseClass * WWMouse;
extern WinTimerClass * WindowsTimer;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass ModeXBuff;
extern PaletteClass BlackPalette;
extern DDEServerClass DDEServer;
extern AllSurfacesClass AllSurfaces;
extern unsigned char * _ShapeBuffer;
extern int ScreenWidth;
extern int ScreenHeight;
extern HWND MainWindow;
extern int ReadyToQuit;
extern bool RunningAsDLL;
extern bool RunningFromEditor;
extern bool SpawnedFromWChat;
extern bool SoundOn;
extern int MouseInstalled;
extern bool BreakoutAllowed;
extern bool SlowPalette;
extern bool AllowHardwareBlitFills;
extern int WindowList[9][2];
extern void (*Memory_Error)(void);
extern void (*Memory_Error_Exit)(char * string);
void Memory_Error_Handler(void);

extern "C" {
	extern char * BigShapeBufferStart;
	extern char * TheaterShapeBufferStart;
	extern BOOL UseBigShapeBuffer;
	extern bool IsTheaterShape;
}

cnc_long Ram_Free(int type);
bool Parse_Command_Line(int argc, char ** argv);
cnc_long Disk_Space_Available(void);
void Create_Main_Window(HINSTANCE instance, int command_show, int width, int height);
bool Audio_Init(HWND window, int bits, bool stereo, int rate, int param);
bool Set_Video_Mode(HWND window, int width, int height, int bits);
void Check_Use_Compressed_Shapes(void);
bool Read_Private_Config_Struct(FileClass & file, NewConfigType * config);
void Main_Game(int argc, char ** argv);
void Check_From_WChat(char * file);
void GlyphX_Debug_Print(char const * text);
void Sound_End(void);
void Free_Heaps(void);
void DLL_Shutdown(void);
void Free(void * ptr);
int MessageBox(HWND window, char const * text, char const * caption, unsigned type);
int PostMessage(HWND window, unsigned message, WPARAM wparam, LPARAM lparam);
unsigned GetModuleFileName(HINSTANCE instance, char * buffer, unsigned size);

struct StartupStubRecord {
	int RamFreeCalls;
	int ParseCalls;
	int DiskCalls;
	int ConfigReadCalls;
	int CreateWindowCalls;
	int AudioInitCalls;
	int VideoModeCalls;
	int MainGameCalls;
	int SoundEndCalls;
	int FreeHeapsCalls;
	int DLLShutdownCalls;
	int MFCDFreeAllCalls;
	int GlyphXPrintCalls;
	int MessageBoxCalls;
	int PostMessageCalls;
	int GetModuleFileNameCalls;
	int CheckWChatCalls;
	int CompressedShapesCalls;
	int KeyboardNews;
	int TimerNews;
	int MouseNews;
	int KeyboardChecks;
	int KeyboardGets;
	int IniLoads;
	int IniSaves;
	int IniPutBools;
	int OptionsAdjustCalls;
	int ClearCalls;
	int SeenAttachCalls;
	int SetSocketCalls;
	int LastVideoWidth;
	int LastVideoHeight;
	int LastCreateWidth;
	int LastCreateHeight;
	int LastMessageBoxType;
	int LastPostMessage;
	int MainGameArgc;
	char LastGlyphX[128];
	char MainGameArgv0[256];
	char ExePathCopy[256];
	char LastPutBoolSection[64];
	char LastPutBoolEntry[64];
	int LastPutBoolValue;
};

extern StartupStubRecord StubRecord;
extern cnc_long StubRamFreeValue;
extern bool StubParseResult;
extern cnc_long StubDiskFreeValue;
extern bool StubConfigAvailable;
extern bool StubAudioResult;
extern bool StubDDEGameInfo;
extern int StubVideoResults[8];
extern int StubVideoResultCount;
extern int StubVideoResultIndex;
extern char StubExePath[256];

void Stub_Reset(void);
void Stub_INI_Clear(void);
void Stub_INI_Set(char const * section, char const * entry, char const * value);
void Stub_SetVideoResults(int const * results, int count);

#endif
