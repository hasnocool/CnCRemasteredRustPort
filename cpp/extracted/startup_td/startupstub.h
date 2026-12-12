#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/STARTUP.CPP` needs from the game object model.
//
// `STARTUP.CPP` includes `function.h`, `conio.h`, `io.h` and `ccdde.h`.
// Measured with `tools/measure_units.py --defines shipped` (WIN32): 322 own
// live lines reaching FileClass, IPXAddressClass, Keyboard, RawFileClass,
// WWMouseClass and WinTimerClass. This stub supplies exactly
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
// Shipped values pinned here (asserted by tools/prepare_startup_td.py):
// INIT_FREE_DISK_SPACE 4194304 (DEFINES.H:165); GameType order
// (DEFINES.H:2503-2510); MEM_NORMAL 0 / MEM_CLEAR 0x10 (WWALLOC.H).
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
#define INIT_FREE_DISK_SPACE 4194304
#define MEM_CLEAR_VALUE 0x10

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
		cnc_long Size(void);
		cnc_long Read(void * buffer, cnc_long size);
		cnc_long Write(void const * buffer, cnc_long size);
		int Available;
};

class Keyboard {
	public:
		static void Clear(void);
		static int Check(void);
		int Get(void);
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

class MixFileClass {
	public:
		static void Free_All(void);
};

class SpecialClass {
	public:
		SpecialClass(void);
		int IsFromInstall;
		int IsFromWChat;
};

class OptionsClass {
	public:
		OptionsClass(void);
		void Adjust_Variables_For_Resolution(void);
		int GameSpeed;
		int AdjustCalls;
};

extern NewConfigType NewConfig;
extern int IsBridge;
extern IPXAddressClass BridgeNet;
extern SpecialClass Special;
extern OptionsClass Options;
extern IPXClass Ipx;
extern Keyboard Kbd;
extern WWMouseClass * WWMouse;
extern WinTimerClass * WindowsTimer;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass ModeXBuff;
extern DDEServerClass DDEServer;
extern unsigned char * Palette;
extern bool MMXAvailable;
extern bool IsV107;
extern int ScreenWidth;
extern int ScreenHeight;
extern HWND MainWindow;
extern bool ReadyToQuit;
extern bool RunningAsDLL;
extern BOOL CC95AlreadyRunning;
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
bool Read_Private_Config_Struct(char * profile, NewConfigType * config);
void * Load_Alloc_Data(RawFileClass & file);
char * WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * retbuffer, int retbuffer_size, char * profile);
int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char * profile);
bool WWWritePrivateProfileString(char const * section, char const * entry, char const * string, char * profile);
void Uninit_Game(void);
int Get_Key(void);
HWND FindWindow(char const * class_name, char const * window_name);
int SetForegroundWindow(HWND window);
int ShowWindow(HWND window, int command);
extern "C" {
	bool __cdecl Detect_MMX_Availability(void);
	void __cdecl Init_MMX(void);
}
void Main_Game(int argc, char ** argv);
void Prog_End(char const * why = 0, bool fatal = false);
#ifndef TXT_UNABLE_TO_SET_VIDEO_MODE
#define TXT_UNABLE_TO_SET_VIDEO_MODE 733
#endif
void CCDebugString(char const * text);
#ifndef SW_RESTORE
#define SW_RESTORE 9
#endif
typedef enum DirType {
	DIR_N = 0,
	DIR_NE,
	DIR_E,
	DIR_SE,
	DIR_S,
	DIR_SW,
	DIR_W,
	DIR_NW,
	DIR_MAX
} DirType;
void Check_From_WChat(char * file);
void GlyphX_Debug_Print(char const * text);
void Sound_End(void);
void Free_Heaps(void);
void DLL_Shutdown(void);
void Free(void * ptr);
int MessageBox(HWND window, char const * text, char const * caption, unsigned type);
int PostMessage(HWND window, unsigned message, WPARAM wparam, LPARAM lparam);
unsigned GetModuleFileName(HINSTANCE instance, char * buffer, unsigned size);

#ifdef MEM_NORMAL
#undef MEM_NORMAL
#endif
#ifdef MEM_CLEAR
#undef MEM_CLEAR
#endif
typedef enum MemType {
	MEM_NORMAL = 0x0000,
	MEM_CLEAR = 0x0010
} MemType;

void * operator new(size_t size, MemType type);
void * operator new[](size_t size, MemType type);
void * Alloc(unsigned size, MemType type);
char * Text_String(int id);
extern GameType GameToPlay;
#ifdef __cplusplus
extern "C" {
#endif
int stricmp(char const * a, char const * b);
#ifdef __cplusplus
}
#endif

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
	int LoadAllocCalls;
	int ProfileGetCalls;
	int ProfileIntCalls;
	int ProfileWriteCalls;
	int RawSizeCalls;
	int RawReadCalls;
	int RawReadLastLen;
	int RawWriteCalls;
	int RawWriteLastLen;
	char RawWriteLastText[512];
	int FindWindowCalls;
	int SetForegroundCalls;
	int ShowWindowCalls;
	int MMXDetectCalls;
	int InitMMXCalls;
	int MixFreeAllCalls;
	int UninitGameCalls;
	int GetKeyCalls;
	int KeyboardCheckCalls;
	int KeyboardClearCalls;
	int ConfigStructCalls;
	char LastFindWindowClass[64];
	char LastFindWindowName[64];
	int QuitAfter;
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
extern bool StubMMXResult;
extern void * StubFindWindowResult;
extern char StubRawData[8192];
extern cnc_long StubRawLen;

void Stub_Reset(void);
void Stub_INI_Clear(void);
void Stub_INI_Set(char const * section, char const * entry, char const * value);
void Stub_SetVideoResults(int const * results, int count);
void Stub_SetRawContent(char const * text);

#endif
