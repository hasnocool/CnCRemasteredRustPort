#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure TIBERIANDAWN/INTERNET.CPP needs from the object model.
//
// INTERNET.CPP is live under the shipped defines (WIN32; measured 198
// own live lines, classes CCFileClass/RawFileClass) but includes
// "function.h", "tcpip.h" and "ccdde.h". The TcpipManagerClass those
// headers declare is not reached by any live line (the remote-connect
// entry points INTERNET.H declares have no bodies in the unit), so
// this stub carries exactly the reached slice:
//
//   * the Win32 scalar typedefs the unit spells (BOOL, HWND, HKEY,
//     DWORD), with the shipped spellings;
//   * HousesType / PlayerColorType (DEFINES.H, verbatim values) and
//     the SessionClass fields Read_Game_Options writes (SESSION.H),
//     GameOptionsType included, over a fixed scenario list standing
//     in for DynamicVectorClass<MultiMission*>;
//   * SpecialClass (SPECIAL.H: the thirteen shipped bit fields plus
//     the 128-byte padding) and the EXTERNS.H globals the unit writes
//     (Session, Special, Options, BuildLevel, Seed, UnitBuildPenalty,
//     RequiredCD, RunningAsDLL);
//   * RawFileClass / CCFileClass flattened to the reached methods
//     (Set_Name, Is_Available, Read, Size, Close, Get_CD_Drive) as
//     recorders with harness-set contents;
//   * DDEServerClass flattened to Get_MPlayer_Game_Info (CCDDE.H),
//     a recorder holding harness-set game-info text;
//   * WWGetPrivateProfileString/Int (FUNCTION.H:829-832) over a real
//     miniature INI scan of the profile buffer, plus the free
//     helpers the live lines call: FindWindow, Get_CD_Index,
//     Expansion_CS_Present, Force_CD_Available and Emergency_Exit
//     (a recorder that returns, so the harness can compare the
//     continuation; the shipped body exits the process).
//
// The PlanetWestwood globals tcpip.h declares are defined by
// INTERNET.CPP itself, as shipped.
#ifndef INTERNETSTUB_H
#define INTERNETSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>

#ifndef TRUE
#define TRUE 1


#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef int BOOL;
typedef void *HWND;
typedef void *HKEY;
typedef uint32_t DWORD;
typedef unsigned int UINT;
typedef int32_t LONG;

#ifndef IP_ADDRESS_MAX
#define IP_ADDRESS_MAX 40
#endif
#define DESCRIP_MAX 44
#define MPLAYER_NAME_MAX 12

/* `DEFINES.H:1171-1195`, verbatim values. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4
} HousesType;

/* `DEFINES.H:1226-1243`, verbatim values. */
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,
	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

/* `SESSION.H:444-454`, verbatim field order. */
typedef struct GameOptionsType {
	int ScenarioIndex;
	int Bases;
	int Credits;
	int Tiberium;
	int Goodies;
	int Ghosts;
	int UnitCount;
	int AIPlayers;
	char ScenarioDescription[DESCRIP_MAX];
} GameOptionsType;

/* `SESSION.H:418-441`'s reached slice: Description() only. */
class MultiMission {
	public:
		char const *Description(void) const {return(ScenarioDescription);}
		char ScenarioDescription[DESCRIP_MAX];
};

/* `SESSION.H:581`'s reached slice over fixed storage. */
class ScenarioListClass {
	public:
		int Count(void) const {return(ItemCount);}
		MultiMission *operator[](int index) {return(Items[index]);}
		MultiMission *Items[8];
		int ItemCount;
};

/* `SESSION.H:459ff`'s reached fields, flattened in shipped order. */
class SessionClass {
	public:
		GameOptionsType Options;
		char Handle[MPLAYER_NAME_MAX];
		PlayerColorType PrefColor;
		PlayerColorType ColorIdx;
		HousesType House;
		uint32_t MaxAhead;
		uint32_t FrameSendRate;
		ScenarioListClass Scenarios;
		char GameName[MPLAYER_NAME_MAX];
		void Read_Scenario_Descriptions(void);
};
extern SessionClass Session;

/* `SPECIAL.H:38-128`: the shipped bit fields and padding. */
class SpecialClass {
	public:
		unsigned IsShadowGrow:1;
		unsigned IsSpeedBuild:1;
		unsigned IsFromInstall:1;
		unsigned IsCaptureTheFlag:1;
		unsigned IsInert:1;
		unsigned IsThreePoint:1;
		unsigned IsTGrowth:1;
		unsigned IsTSpread:1;
		unsigned IsFromWChat:1;
		unsigned UseMCVDeploy:1;
		unsigned IsMCVDeploy:1;
		unsigned IsEarlyWin:1;
		unsigned ModernBalance:1;
		unsigned char SaveLoadPadding[128];
};
extern SpecialClass Special;

/* `OPTIONS.H:38ff`'s reached field (via GameOptionsClass). */
class GameOptionsClass {
	public:
		unsigned int GameSpeed;
};
extern GameOptionsClass Options;

extern int BuildLevel;
extern int Seed;
extern int UnitBuildPenalty;
extern int RequiredCD;
extern bool RunningAsDLL;

/* `RAWFILE.H:157-161`'s reached slice. */
class RawFileClass {
	public:
		RawFileClass(void);
		RawFileClass(char const *filename);
		char const *Set_Name(char const *filename);
		int Is_Available(int forced = false);
		cnc_long Read(void *buffer, cnc_long size);
		cnc_long Size(void);
	private:
		char FileName[256];
};

/* `CCFILE.H:60-68`'s reached slice. */
class CCFileClass {
	public:
		CCFileClass(char const *filename);
		CCFileClass(void);
		int Is_Available(int forced = false);
		cnc_long Read(void *buffer, cnc_long size);
		void Close(void);
		static int Get_CD_Drive(void);
	private:
		char FileName[256];
};

/* `CCDDE.H:44-58`'s reached slice. */
class DDEServerClass {
	public:
		enum {
			DDE_CONNECTION_FAILED = 1
		};
		char *Get_MPlayer_Game_Info(void);
		int Get_MPlayer_Game_Info_Length(void) {return(MPlayerGameInfoLength);}
		/* Public in the stub so the recorder setter can stage them. */
		char *MPlayerGameInfo;
		int MPlayerGameInfoLength;
};
extern DDEServerClass DDEServer;

char *WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char const *profile);
int WWGetPrivateProfileInt(char const *section, char const *entry, int def, char const *profile);
HWND FindWindow(char const *class_name, char const *window_name);
int Get_CD_Index(int cd_drive, int timeout);
bool Expansion_CS_Present(void);
bool Force_CD_Available(int cd);
void Emergency_Exit(int code);

/* The PlanetWestwood globals INTERNET.CPP defines (externs from TCPIP.H). */
extern char PlanetWestwoodIPAddress[IP_ADDRESS_MAX];
extern cnc_long PlanetWestwoodPortNumber;
extern bool PlanetWestwoodIsHost;

/* The recorder the stub TU, lib.rs and the harness share. */
struct CNC_INTERNET_Record {
	int RawCtorCalls;
	char RawName[64];
	int RawSetNameCalls;
	int RawIsAvailableCalls;
	int RawReadCalls;
	int RawSizeCalls;
	int RawAvailable;
	int RawSizeVal;
	unsigned char RawFill[256];
	int RawFillLen;
	int CCFileCtorCalls;
	char CCFileName[64];
	int CCFileIsAvailableCalls;
	int CCFileReadCalls;
	int CCFileCloseCalls;
	int CCFileAvailable;
	unsigned char CCFileFill[512];
	int CCFileFillLen;
	int CDDrive;
	int GetCDDriveCalls;
	int DDEGetInfoCalls;
	int DDEInfoLen;
	int DDEInfoSet;
	char DDEInfo[1024];
	int ProfileStringCalls;
	int ProfileIntCalls;
	char LastSection[32];
	char LastEntry[32];
	void *FindWindowResult;
	int FindWindowCalls;
	int ExpansionCS;
	int ExpansionCSCalls;
	int GetCDIndexResult;
	int GetCDIndexCalls;
	int GetCDIndexLastDrive;
	int GetCDIndexLastTimeout;
	int ForceCDResult;
	int ForceCDCalls;
	int ForceCDLastArg;
	int EmergencyExitCalls;
	int EmergencyExitLastCode;
	int ReadScenarioDescriptionsCalls;
	char ScenarioDescs[8][64];
	int ScenarioCount;
	int SeenWidth;
	int SeenHeight;
	int ClearCalls;
	int FancyCalls;
	int FormatCalls;
	int FormatWidth;
	int FormatHeight;
	int DialogCalls;
	int CaptionCalls;
	int LoadTitleCalls;
	int BlitCalls;
	int SetPaletteCalls;
	int SetLogicPageCalls;
	int HideMouseCalls;
	int ShowMouseCalls;
	int SendDDECalls;
	int SendDDELastLen;
	int SendDDELastType;
	int TextButtonCtorCalls;
	int TextButtonDrawCalls;
	int TextButtonInputCalls;
	int ButtonInput;
	int MessageBoxCalls;
	int MessageBoxLastText;
	int MessageBoxResult1;
	int MessageBoxResult2;
	int KeyboardCheckCalls;
	int KeyboardCheckResult;
};

extern "C" {
CNC_INTERNET_Record *CNC_INTERNET_Record_Get(void);
void CNC_INTERNET_Record_Reset(void);
void CNC_INTERNET_Raw_Set(int available, int size_val, unsigned char const *fill, int fill_len);
void CNC_INTERNET_CCFile_Set(int available, unsigned char const *fill, int fill_len);
void CNC_INTERNET_DDE_Info_Set(char const *text);
void CNC_INTERNET_FindWindow_Set(void *result);
void CNC_INTERNET_ExpansionCS_Set(int present);
void CNC_INTERNET_CDDrive_Set(int drive);
void CNC_INTERNET_GetCDIndex_Set(int result);
void CNC_INTERNET_ForceCD_Set(int result);
void CNC_INTERNET_Scenario_Set(int index, char const *desc);
void CNC_INTERNET_Scenario_Count_Set(int count);
void CNC_INTERNET_Seen_Set(int width, int height);
void CNC_INTERNET_ButtonInput_Set(int value);
void CNC_INTERNET_MessageBox_Set(int result1, int result2);
void CNC_INTERNET_KeyboardCheck_Set(int value);
void CNC_INTERNET_Format_Set(int width, int height);
}

/* ---- TD-only surface (the TD menu body is live, RA's is #if (0)) ---- */
#define TXT_NONE 0
#define TXT_CANCEL 27
#define TXT_OK 37
#define TXT_CONNECTING 728
#define TXT_EXPLAIN_REGISTRATION 729
#define TXT_REGISTER 730
#define TXT_ERROR_UNABLE_TO_RUN_WCHAT 731

#define TPF_CENTER 0x0001
#define TPF_6PT_GRAD 0x0002
#define TPF_USE_GRAD_PAL 0x0004
#define TPF_NOSHADOW 0x0008
#define TBLACK 0
#define CC_GREEN 1

typedef int KeyNumType;
#define KN_ESC 27
#define KN_BUTTON 0x8000

class GraphicBufferClass {
	public:
		int Get_Width(void) const;
		int Get_Height(void) const;
		void Clear(void);
};
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass * LogicPage;
extern unsigned char * Palette;

class AllSurfacesClass {
	public:
		int SurfacesRestored;
		AllSurfacesClass(void) : SurfacesRestored(0) {}
};
extern AllSurfacesClass AllSurfaces;

class TextButtonClass {
	public:
		TextButtonClass(int id, int text, int flags, int x, int y, int w, int h);
		void Draw_Me(bool redraw);
		KeyNumType Input(void);
		int Id;
		int TextId;
		int Flags;
		int X;
		int Y;
		int W;
		int H;
};

class CCMessageBox {
	public:
		CCMessageBox(void) {}
		int Process(int text, int ok);
		int Process(int text, int button1, int button2);
};

class Keyboard {
	public:
		static int Check(void);
};

void Fancy_Text_Print(int text, int x, int y, int fg, int bg, int flags);
void Format_Window_String(char *text, int height, int &width, int &height_out);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Load_Title_Screen(char const *filename, GraphicBufferClass *page, unsigned char *palette);
void Blit_Hid_Page_To_Seen_Buff(void);
void Set_Palette(unsigned char *palette);
void Set_Logic_Page(GraphicBufferClass &page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Send_Data_To_DDE_Server(char *data, int len, int type);
char *Text_String(int id);

/* Flat MPlayer globals (TD SESSION.H/EXTERNS.H reached slice). */
extern char MPlayerName[MPLAYER_NAME_MAX];
extern char MPlayerGameName[MPLAYER_NAME_MAX];
extern int MPlayerColorIdx;
extern int MPlayerPrefColor;
extern HousesType MPlayerHouse;
extern unsigned char MPlayerLocalID;
extern int MPlayerBases;
extern int MPlayerCredits;
extern int MPlayerTiberium;
extern int MPlayerGoodies;
extern int MPlayerGhosts;
extern int MPlayerUnitCount;
extern cnc_ulong MPlayerMaxAhead;
extern cnc_ulong FrameSendRate;
extern int ScenarioIdx;
extern unsigned Scenario;
extern bool GameStatisticsPacketSent;
extern bool SpawnedFromWChat;

inline unsigned short Build_MPlayerID(int c_idx, HousesType htype) { return ((c_idx << 4) | htype); }

#endif
