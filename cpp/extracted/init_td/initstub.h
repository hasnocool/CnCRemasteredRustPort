#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `init.cpp` needs from the rest of the game -- Red Alert copy.
//
// `REDALERT/INIT.CPP` includes `function.h` (the umbrella), `loaddlg.h`,
// `ccdde.h`, `sha.h` and the MS-DOS headers. Measured with
// `tools/measure_units.py --defines shipped`: 1263 own live lines; the
// `*Class` names its live lines reach are AircraftClass, AircraftTypeClass,
// AnimClass, AnimTypeClass, BuildingClass, BuildingTypeClass, BulletClass,
// BulletTypeClass, CCFileClass, CDFileClass, CountDownTimerClass,
// FactoryClass, GadgetClass, GameOptionsClass, GraphicBufferClass,
// HouseClass, HouseTypeClass, INIClass, IPXAddressClass, InfantryClass,
// InfantryTypeClass, LoadOptionsClass, ObjectTypeClass, OverlayClass,
// OverlayTypeClass, RAMFileClass, SidebarClass, SmudgeClass, SmudgeTypeClass,
// SpecialClass, TeamClass, TeamTypeClass, TemplateClass, TemplateTypeClass,
// TerrainClass, TerrainTypeClass, ThemeClass, TriggerClass, TriggerTypeClass,
// UnitTypeClass, VesselTypeClass.
//
// Shipped defines (REDALERT .vcxproj + DEFINES.H): WIN32, ENGLISH,
// FIXIT_CSII, FIXIT_VERSION_3, FIXIT_ANTS, FIXIT_NAME_OVERRIDE,
// FIXIT_DIFFICULTY, FIXIT_PATCH_108 (+ STEVES_LOAD_OVERRIDE), DVD, NETWORK,
// TIMING_FIX 1, MPATH 0, TEN 0. CHEAT_KEYS / VIRGIN_CHEAT_KEYS need
// INTERNAL_VERSION / PLAYTEST_VERSION and are off; WOLAPI_INTEGRATION and
// WINSOCK_IPX are never defined; DONGLE and MPEGMOVIE are commented out.
//
// Everything reached from the live bodies is de-virtualised here to the
// exact members used, as recorders over plain storage, translated with the
// unit (`initstub.cpp`) so both halves of the differential harness run the
// same closure. Widths pinned to shipped where the unit observes them:
// HousesType the signed char, PlayerColorType the signed char, ThemeType
// the signed char, VQType plain int, DiffType the unsigned char, counts
// HOUSE_COUNT 20 / STRUCT_COUNT 87 / AIRCRAFT_COUNT 7 / INFANTRY_COUNT 26 /
// BULLET_COUNT 18 / ANIM_COUNT 89 / UNIT_COUNT 22 / VESSEL_COUNT 7 /
// TEMPLATE_COUNT 401 / TERRAIN_COUNT 35 / OVERLAY_COUNT 25 /
// SMUDGE_COUNT 15 (DEFINES.H enum blocks, FIXIT_CSII on). `CRCEngine` is
// CRC.H/CRC.CPP verbatim (the shipped body behind `Calculate_CRC`).
// Narrowed (only recorded / boolean use): SpecialClass one-bit fields are
// plain unsigned, NewUnitsEnabled/SecretUnitsEnabled plain bool,
// RemapControlType field order (RemapTable/FontRemap first; every use is
// by name), NetNumType/NetNodeType plain byte arrays.
#ifndef INITSTUB_H
#define INITSTUB_H

#include <assert.h>
#include <ctype.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <time.h>

/* The shipped CRC/Obfuscate semantics are 32-bit `long` (MSVC); pin the
** engine to `cnc_long` here and in the unit body (tools/prepare_init.py
** rewrites the body's `long` tokens, the cpp/extracted/crc precedent). */
typedef int32_t cnc_long;

/* Shipped defines (see header comment). */
#define WIN32 1
#define ENGLISH 1
#define FIXIT_CSII 1
#define FIXIT_VERSION_3 1
#define FIXIT_ANTS 1
#define FIXIT_NAME_OVERRIDE 1
#define FIXIT_DIFFICULTY 1
#define FIXIT_PATCH_108 1
#define STEVES_LOAD_OVERRIDE 1
#define DVD 1
#define NETWORK 1
#define TIMING_FIX 1
#define MPATH 0
#define TEN 0
#define RESFACTOR 2
#define SIDEBAR_WID 80
#define _MAX_PATH 260
#define ARRAY_SIZE(x) (int)(sizeof(x) / sizeof((x)[0]))
#define SPEECH_BUFFER_SIZE 50000L
#define THEATER_BUFFER_SIZE 1100000L
#define SHAPE_BUFFER_SIZE 131072L
#define TIMER_SECOND 60
#define FADE_PALETTE_FAST (TIMER_SECOND / 8)
#define FADE_PALETTE_MEDIUM (TIMER_SECOND / 4)
#define FADE_PALETTE_SLOW (TIMER_SECOND / 2)
#define MAX_MULTI_NAMES 8
#define MAX_MULTI_GAMES 4
#define MAX_MESSAGE_LENGTH 120
#define READ 1
#define WRITE 2
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define MEM_CLEAR 0x0001
#define MEM_REAL 0x0002
void *operator new(size_t size, int flags);
void *operator new[](size_t size, int flags);
#define BM_DEFAULT 0
#define PARM_INSTALL ((cnc_long)0xD95C68A2)
#define PARM_EASY ((cnc_long)0x59E975CE)
#define PARM_HARD ((cnc_long)0xACFE9D13)
#define PARM_SPECIAL ((cnc_long)0x11CA05BB)
#define FOREIGN_VERSION_NUMBER 6
#define FONT3 "3point.fnt"
#define FONT6 "6point.fnt"
#define FONT8 "8point.fnt"
#define TPF_6POINT 0x0001
#define TPF_FULLSHADOW 0x0040
#define TPF_RIGHT 0x0200
#define AIRCRAFT_MAX 100
#define ANIM_MAX 200
#define BUILDING_MAX 500
#define BULLET_MAX 50
#define INFANTRY_MAX 500
#define OVERLAY_MAX 1
#define SMUDGE_MAX 1
#define TEAM_MAX 60
#define TEMPLATE_MAX 1
#define TERRAIN_MAX 500
#define TRIGGER_MAX 80
#define UNIT_MAX 500
#define TEAMTYPE_MAX 60
#define WAYPT_COUNT 256
#define FACTORY_MAX 32
#define KN_LCTRL 0x1011
#define KN_RCTRL 0x1011

/* WWSTD.H ColorType order: TBLACK 0 .. WHITE 15. */
#define TBLACK 0
#define BLACK 12
#define GREY 13
#define DKGREY GREY
#define LTGREY 14
#define WHITE 15

/* DEFINES.H TPF flags (2854-2895). */
#define TPF_CENTER 0x0100
#define TPF_TEXT 0x0006
#define TPF_DROPSHADOW 0x0020
#define TPF_BUTTON (TPF_CENTER | 0x0006 | 0x0010)

/* CONQUER.H text ids the live bodies pass (values pinned). */
#define TXT_NONE 0
#define TXT_CANCEL 19
#define TXT_OK 23
#define TXT_CD_DIALOG_1 337
#define TXT_CD_ERROR1 339
#define TXT_ALLIES 473
#define TXT_SOVIET 474
#define TXT_CHOOSE 483
#define TXT_STAND_BY 511

/* LANGUAGE.H English strings. */
#define TEXT_INVALID "Invalid option switch.\n"
#define TEXT_OPTIONS "Red Alert (c) 1996, Westwood Studios\r\n"
#define TEXT_NO_MOUSE "Red Alert is unable to detect your mouse driver."

/* MSVC helpers the shipped bodies call. */
inline unsigned int Init_Lrotl(unsigned int x, int n) { return((x << n) | (x >> (32 - n))); }
inline char * strupr(char * s) { for (char * p = s; *p; p++) *p = (char)toupper((unsigned char)*p); return s; }
inline char * strrev(char * s) { int n = (int)strlen(s); for (int i = 0; i < n / 2; i++) { char t = s[i]; s[i] = s[n - 1 - i]; s[n - 1 - i] = t; } return s; }
inline int stricmp(char const * a, char const * b) { return strcasecmp(a, b); }
inline int strnicmp(char const * a, char const * b, size_t n) { return strncasecmp(a, b, n); }

/* DEFINES.H enumerations, shipped values. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN = 0, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND, HOUSE_UKRAINE,
	HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD, HOUSE_BAD,
	HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3,
	HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7, HOUSE_MULTI8,
	HOUSE_COUNT, HOUSE_FIRST = 0
} HousesType;
inline HousesType operator++(HousesType & ht) { ht = (HousesType)(((int)ht) + 1); return ht; }
#define HOUSE_MAX (HOUSE_COUNT + 1)

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD = 0, PCOLOR_LTBLUE, PCOLOR_RED, PCOLOR_GREEN, PCOLOR_ORANGE,
	PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN, PCOLOR_TYPE, PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE, PCOLOR_COUNT, PCOLOR_FIRST = 0
} PlayerColorType;
inline PlayerColorType operator++(PlayerColorType & p) { p = (PlayerColorType)(((int)p) + 1); return p; }
inline PlayerColorType operator++(PlayerColorType & p, int) { PlayerColorType o = p; ++p; return o; }

typedef enum DiffType : unsigned char {
	DIFF_EASY = 0, DIFF_NORMAL, DIFF_HARD, DIFF_COUNT, DIFF_FIRST = 0
} DiffType;

typedef enum ThemeType : char {
	THEME_NONE = -1, THEME_AIRSTRIKE = 0, THEME_80MX, THEME_CHRG, THEME_CREP,
	THEME_DRIL, THEME_DRON, THEME_FIST, THEME_RECON, THEME_VOICE, THEME_HEAVYG,
	THEME_J1, THEME_JDI_V2, THEME_RADIO, THEME_RAIN, THEME_AOI, THEME_CCTHANG,
	THEME_DIE, THEME_FWP, THEME_IND, THEME_IND2, THEME_JUSTDOIT, THEME_LINEFIRE,
	THEME_MARCH, THEME_MECHMAN, THEME_NOMERCY, THEME_OTP, THEME_PRP, THEME_ROUT,
	THEME_HEART, THEME_STOPTHEM, THEME_TROUBLE, THEME_WARFARE, THEME_BFEARED,
	THEME_IAM, THEME_WIN1, THEME_MAP1, THEME_VALKYRIE, THEME_COUNT,
	THEME_LAST = THEME_BFEARED, THEME_FIRST = 0
} ThemeType;


typedef enum VQType {
	VQ_NONE = -1,
	VQ_AAGUN = 0, VQ_MIG, VQ_SFROZEN, VQ_AIRFIELD, VQ_BATTLE, VQ_BMAP,
	VQ_BOMBRUN, VQ_DPTHCHRG, VQ_GRVESTNE, VQ_MONTPASS, VQ_MTNKFACT,
	VQ_CRONTEST, VQ_OILDRUM, VQ_ALLYEND, VQ_RADRRAID, VQ_SHIPYARD,
	VQ_SHORBOMB, VQ_SITDUCK, VQ_SLNTSRVC, VQ_SNOWBASE, VQ_EXECUTE,
	VQ_TITLE, VQ_NUKESTOK, VQ_V2ROCKET, VQ_SEARCH, VQ_BINOC, VQ_ELEVATOR,
	VQ_FROZEN, VQ_MCV, VQ_SHIPSINK, VQ_SOVMCV, VQ_TRINITY, VQ_ALLYMORF,
	VQ_APCESCPE, VQ_BRDGTILT, VQ_CRONFAIL, VQ_STRAFE, VQ_DESTROYR, VQ_DOUBLE,
	VQ_FLARE, VQ_SNSTRAFE, VQ_LANDING, VQ_ONTHPRWL, VQ_OVERRUN, VQ_SNOWBOMB,
	VQ_SOVCEMET, VQ_TAKE_OFF, VQ_TESLA, VQ_SOVIET8, VQ_SPOTTER, VQ_SCENE1,
	VQ_SCENE2, VQ_SCENE4, VQ_SOVFINAL, VQ_ASSESS, VQ_SOVIET10, VQ_DUD,
	VQ_MCV_LAND, VQ_MCVBRDGE, VQ_PERISCOP, VQ_SHORBOM1, VQ_SHORBOM2,
	VQ_SOVBATL, VQ_SOVTSTAR, VQ_AFTRMATH, VQ_SOVIET11, VQ_MASASSLT,
	VQ_REDINTRO, VQ_SOVIET1, VQ_SOVIET2, VQ_SOVIET3, VQ_SOVIET4, VQ_SOVIET5,
	VQ_SOVIET6, VQ_SOVIET7, VQ_INTRO_MOVIE, VQ_AVERTED, VQ_COUNTDWN,
	VQ_MOVINGIN, VQ_ALLIED10, VQ_ALLIED12, VQ_ALLIED5, VQ_ALLIED6, VQ_ALLIED8,
	VQ_TANYA1, VQ_TANYA2, VQ_ALLY10B, VQ_ALLY11, VQ_ALLY14, VQ_ALLY9, VQ_SPY,
	VQ_TOOFAR, VQ_SOVIET12, VQ_SOVIET13, VQ_SOVIET9, VQ_BEACHEAD,
	VQ_SOVIET14, VQ_SIZZLE, VQ_SIZZLE2, VQ_ANTEND, VQ_ANTINTRO,
	VQ_RETALIATION_ALLIED1, VQ_RETALIATION_ALLIED2, VQ_RETALIATION_ALLIED3,
	VQ_RETALIATION_ALLIED4, VQ_RETALIATION_ALLIED5, VQ_RETALIATION_ALLIED6,
	VQ_RETALIATION_ALLIED7, VQ_RETALIATION_ALLIED8, VQ_RETALIATION_ALLIED9,
	VQ_RETALIATION_ALLIED10, VQ_RETALIATION_SOVIET1, VQ_RETALIATION_SOVIET2,
	VQ_RETALIATION_SOVIET3, VQ_RETALIATION_SOVIET4, VQ_RETALIATION_SOVIET5,
	VQ_RETALIATION_SOVIET6, VQ_RETALIATION_SOVIET7, VQ_RETALIATION_SOVIET8,
	VQ_RETALIATION_SOVIET9, VQ_RETALIATION_SOVIET10, VQ_RETALIATION_WINA,
	VQ_RETALIATION_WINS, VQ_RETALIATION_ANTS,
	VQ_COUNT, VQ_FIRST = 0
} VQType;
inline VQType & operator--(VQType & v) { v = (VQType)(((int)v) - 1); return v; }
inline VQType operator--(VQType & v, int) { VQType o = v; --v; return o; }

typedef enum GameType {
	GAME_NORMAL = 0, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum ScenarioPlayerType {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI = 0, SCEN_PLAYER_NOD,
	SCEN_PLAYER_JP, SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT, SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirType {
	SCEN_DIR_NONE = -1, SCEN_DIR_EAST = 0, SCEN_DIR_WEST,
	SCEN_DIR_COUNT, SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarType {
	SCEN_VAR_NONE = -1, SCEN_VAR_A = 0, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D
} ScenarioVarType;

typedef enum ModemGameType {
	MODEM_NULL_HOST = 0, MODEM_NULL_JOIN, MODEM_DIALER, MODEM_ANSWERER
} ModemGameType;

typedef enum CommProtocolType {
	COMM_PROTOCOL_SINGLE_NO_COMP = 0, COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP, COMM_PROTOCOL_COUNT,
	DEFAULT_COMM_PROTOCOL = COMM_PROTOCOL_SINGLE_NO_COMP
} CommProtocolType;

typedef enum MouseType {
	MOUSE_NORMAL = 0, MOUSE_N, MOUSE_NE, MOUSE_E, MOUSE_SE, MOUSE_S,
	MOUSE_SW, MOUSE_W, MOUSE_NW
} MouseType;

typedef enum TheaterType {
	THEATER_NONE = -1, THEATER_TEMPERATE = 0, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST = 0
} TheaterType;

typedef enum VoxType {
	VOX_NONE = -1, VOX_FIRST = 0
} VoxType;

/* DEFINES.H *_COUNT heap sizes (FIXIT_CSII on). */
const int STRUCT_COUNT = 87;
const int AIRCRAFT_COUNT = 7;
const int INFANTRY_COUNT = 26;
const int BULLET_COUNT = 18;
const int ANIM_COUNT = 89;
const int UNIT_COUNT = 22;
const int VESSEL_COUNT = 7;
const int TEMPLATE_COUNT = 401;
const int TERRAIN_COUNT = 35;
const int OVERLAY_COUNT = 25;
const int SMUDGE_COUNT = 15;

typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

/* Recorder for the stub surface (initstub.cpp definitions). */
struct InitStubRecord {
	int MFCDNews;
	int MFCDCache;
	int ThemeQueue;
	int ThemeFade;
	int MsgBox;
	int PlayMovie;
	int HeapSet;
	int HeapClear;
	int CCPtrSet;
	int InitHeap;
	int OneTime;
	int ForceCD;
	int LastMovie;
	int LastTheme;
	int LastMsg1;
	int LastMsg2;
	int LastMsg3;
	int LastHeapSize;
	int SetSocketCount;
	int LastSocket;
	int EmergencyExitCount;
	int ProgEndCount;
	int MessageBoxResult;
	int MainMenuResult;
	int DifficultyResult;
	int ForceCDResult;
	bool AftermathInstalled;
	bool CounterstrikeInstalled;
	bool WinsockInitResult;
	bool DDEInfo;
	bool LoadOptionsResult;
	bool StartScenarioResult;
	bool ExpansionDialogResult;
	bool InitNetworkResult;
	bool RemoteConnectResult;
	bool RegInstalled;
	unsigned RegValue;
};
extern InitStubRecord StubRecord;
void Stub_ResetRecord(void);

/* CRC.H CRCEngine, shipped layout; bodies in initstub.cpp (CRC.CPP). */
class CRCEngine {
	public:
		CRCEngine(cnc_long initial = 0) : CRC(initial), Index(0) { StagingBuffer.Composite = 0; }
		cnc_long operator() (void) const { return(Value()); }
		void operator() (char datum);
		cnc_long operator() (void const * buffer, int length);
		operator cnc_long(void) const { return(Value()); }
	protected:
		bool Buffer_Needs_Data(void) const { return(Index != 0); }
		cnc_long Value(void) const {
			if (Buffer_Needs_Data()) return((cnc_long)Init_Lrotl((unsigned int)CRC, 1) + StagingBuffer.Composite);
			return(CRC);
		}
		cnc_long CRC;
		int Index;
		union {
			cnc_long Composite;
			char Buffer[sizeof(cnc_long)];
		} StagingBuffer;
};

/* PK.H PKey, narrowed to the recorder word the unit stores. */
struct PKey {
	int Value;
	PKey(void) : Value(0) {}
};

struct RemapControlType {
	unsigned char RemapTable[256];
	unsigned char FontRemap[32];
	int BrightColor;
	int Color;
	int Shadow;
	int Background;
	int Corners;
	int Highlight;
	int Bright;
	int Underline;
	int Bar;
	int Box;
	RemapControlType(void) : BrightColor(0), Color(0), Shadow(0), Background(0),
		Corners(0), Highlight(0), Bright(0), Underline(0), Bar(0), Box(0) {
		memset(RemapTable, 0, sizeof(RemapTable));
		memset(FontRemap, 0, sizeof(FontRemap));
	}
};
extern RemapControlType ColorRemaps[PCOLOR_COUNT];
extern RemapControlType GreyScheme;
extern RemapControlType MetalScheme;

class PaletteClass {
	public:
		unsigned char Data[768];
		int SetCount;
		int LastFade;
		PaletteClass(void) : SetCount(0), LastFade(-1) { memset(Data, 0, sizeof(Data)); }
		unsigned char * Get_Data(void) { return(Data); }
		unsigned char const * Get_Data(void) const { return(Data); }
		void Set(void) { SetCount++; LastFade = -1; }
		void Set(int fade) { SetCount++; LastFade = fade; }
		void Set(int fade, void (*callback)(void)) { (void)callback; SetCount++; LastFade = fade; }
};
extern unsigned char *CCPalette;
extern unsigned char *WhitePalette;
extern unsigned char *BlackPalette;
extern unsigned char *GamePalette;
extern unsigned char *OriginalPalette;
extern unsigned char *Palette;
extern unsigned char CurrentPalette[768];

class GraphicBufferClass {
	public:
		unsigned char Pixels[320 * 200];
		int ClearCount;
		int BlitCount;
		GraphicBufferClass(void) : ClearCount(0), BlitCount(0) { memset(Pixels, 0, sizeof(Pixels)); }
		GraphicBufferClass(int w, int h, void * p) : ClearCount(0), BlitCount(0) {
			(void)w; (void)h; (void)p; memset(Pixels, 0, sizeof(Pixels));
		}
		void Clear(void) { ClearCount++; memset(Pixels, 0, sizeof(Pixels)); }
		void Blit(GraphicBufferClass & src) { (void)src; BlitCount++; }
		void Fill_Rect(int x1, int y1, int x2, int y2, int color) {
			(void)x1; (void)y1; (void)x2; (void)y2; (void)color;
		}
		int Get_Pixel(int x, int y) const {
			if (x < 0 || x >= 320 || y < 0 || y >= 200) return 0;
			return Pixels[y * 320 + x];
		}
		int Get_Width(void) const { return(320); }
		int Get_Height(void) const { return(200); }
		void Scale(GraphicBufferClass & src, int a, int b, int c, int d, int e, int f, int g, int h) {
			(void)src; (void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g; (void)h;
		}
		void Set_Pixel(int x, int y, int v) {
			if (x < 0 || x >= 320 || y < 0 || y >= 200) return;
			Pixels[y * 320 + x] = (unsigned char)v;
		}
};
extern GraphicBufferClass HidPage;
extern GraphicBufferClass SeenPage;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass SysMemPage;
extern int ScreenHeight;
extern int CurrentCD;

class Buffer {
	public:
		cnc_long BufferSize;
		Buffer(cnc_long size = 0) : BufferSize(size) {}
		Buffer(void) : BufferSize(0) {}
};
extern Buffer * TheaterBuffer;
extern void * SpeechBuffer;
extern VoxType SpeechRecord[2];
extern char const * TutorialText[225];
extern char const * SystemStrings;
extern char const * DebugStrings;
extern char const * NameOverride[25];
extern int NameIDOverride[25];

class CDFileClass {
	public:
		CDFileClass(void) {}
		CDFileClass(char const * filename) { (void)filename; }
		static char const * Get_Search_Path(int index);
};
class CCFileClass : public CDFileClass {
	public:
		unsigned char Data[8192];
		cnc_long DataLen;
		cnc_long Pos;
		char NameBuf[260];
		CCFileClass(char const * filename) : DataLen(0), Pos(0) {
			memset(Data, 0, sizeof(Data));
			if (filename) strncpy(NameBuf, filename, sizeof(NameBuf) - 1), NameBuf[sizeof(NameBuf) - 1] = 0;
			else NameBuf[0] = 0;
		}
		CCFileClass(void) : DataLen(0), Pos(0) { memset(Data, 0, sizeof(Data)); NameBuf[0] = 0; }
		int Is_Available(void) { return StubRecord.RegInstalled ? 1 : 0; }
		int Open(int rights = READ) { (void)rights; Pos = 0; return 1; }
		cnc_long Read(void * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > DataLen) n = DataLen - Pos;
			if (n < 0) n = 0;
			memcpy(buffer, Data + Pos, (size_t)n);
			Pos += n;
			return n;
		}
		cnc_long Write(void const * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > (cnc_long)sizeof(Data)) n = (cnc_long)sizeof(Data) - Pos;
			if (n < 0) n = 0;
			memcpy(Data + Pos, buffer, (size_t)n);
			Pos += n;
			if (Pos > DataLen) DataLen = Pos;
			return n;
		}
		cnc_long Size(void) { return DataLen; }
		static int Set_Search_Drives(char const * drives = NULL);
		static int Clear_Search_Drives(void);
		void Close(void) {}
		static bool Is_There_Search_Drives(void);
};
/* RAM/Raw are flattened (not derived) so the translator keeps the fields. */
class RAMFileClass {
	public:
		unsigned char Data[8192];
		cnc_long DataLen;
		cnc_long Pos;
		RAMFileClass(void const * data, cnc_long size) : DataLen(0), Pos(0) {
			memset(Data, 0, sizeof(Data));
			if (data && size > 0) {
				cnc_long n = size < (cnc_long)sizeof(Data) ? size : (cnc_long)sizeof(Data);
				memcpy(Data, data, (size_t)n);
				DataLen = n;
			}
		}
		cnc_long Read(void * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > DataLen) n = DataLen - Pos;
			if (n < 0) n = 0;
			memcpy(buffer, Data + Pos, (size_t)n);
			Pos += n;
			return n;
		}
		cnc_long Size(void) { return DataLen; }
};
class RawFileClass {
	public:
		unsigned char Data[8192];
		cnc_long DataLen;
		cnc_long Pos;
		RawFileClass(char const * filename) : DataLen(0), Pos(0) {
			(void)filename;
			memset(Data, 0, sizeof(Data));
		}
		int Is_Available(void) { return 0; }
		cnc_long Read(void * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > DataLen) n = DataLen - Pos;
			if (n < 0) n = 0;
			memcpy(buffer, Data + Pos, (size_t)n);
			Pos += n;
			return n;
		}
		cnc_long Size(void) { return DataLen; }
};

class INIClass {
	public:
		int LoadCount;
		INIClass(void) : LoadCount(0) {}
		bool Load(CCFileClass file) { (void)file; LoadCount++; return true; }
		bool Load(CCFileClass file, bool force) { (void)force; return Load(file); }
		bool Load(RAMFileClass file) { (void)file; LoadCount++; return true; }
		bool Get_String(char const * section, char const * entry, char const * def,
			char * buffer, int len) {
			(void)section; (void)entry; (void)def; (void)buffer; (void)len; return false;
		}
		PKey Get_PKey(bool fast) const { PKey k; k.Value = fast ? 111 : 222; return k; }
};
extern INIClass RuleINI;
extern INIClass AftermathINI;
extern PKey FastKey;
extern PKey SlowKey;
extern char const Keys[];
extern unsigned int const PlayCodes[];
extern unsigned int const CheatCodes[];
extern unsigned int const EditorCodes[];

class MFCD {
	public:
		char NameBuf[64];
		MFCD(char const * filename, PKey * key) {
			(void)key;
			if (filename) strncpy(NameBuf, filename, sizeof(NameBuf) - 1), NameBuf[sizeof(NameBuf) - 1] = 0;
			else NameBuf[0] = 0;
			StubRecord.MFCDNews++;
		}
		static bool Cache(char const * filename) { (void)filename; StubRecord.MFCDCache++; return true; }
		static char const * Retrieve(char const * filename) {
			static unsigned char pool[4096];
			unsigned h = 0;
			if (filename) for (char const * p = filename; *p; p++) h = h * 31u + (unsigned char)*p;
			return (char const *)(pool + (h % 2048u));
		}
};
class MixFileClass;
extern MixFileClass * MainMix;
extern MixFileClass * ConquerMix;
extern MixFileClass * GeneralMix;
extern MixFileClass * MoviesMix;
extern MixFileClass * ScoreMix;

class ThemeClass {
	public:
		void Stop(void) { StubRecord.ThemeFade++; }
		void Play_Song(ThemeType theme) { (void)theme; StubRecord.ThemeQueue++; }
		void Queue_Song(ThemeType theme) { StubRecord.ThemeQueue++; StubRecord.LastTheme = (int)theme; }
		void Fade_Out(void) { StubRecord.ThemeFade++; }
		static void Scan(void) {}
};
extern ThemeClass Theme;

class SpecialClass {
	public:
		unsigned IsShadowGrow;
		unsigned IsSpeedBuild;
		unsigned IsFromInstall;
		unsigned IsCaptureTheFlag;
		unsigned IsInert;
		unsigned IsThreePoint;
		unsigned IsTGrowth;
		unsigned IsTSpread;
		unsigned IsFromWChat;
		unsigned IsJurassic;
		unsigned IsEasy;
		unsigned IsDifficult;
		unsigned IsMonoEnabled;
		unsigned IsJuvenile;
		SpecialClass(void) : IsShadowGrow(0), IsSpeedBuild(0), IsFromInstall(0),
			IsCaptureTheFlag(0), IsInert(0), IsThreePoint(0), IsTGrowth(0),
			IsTSpread(0), IsFromWChat(0), IsJurassic(0), IsEasy(0), IsDifficult(0), IsMonoEnabled(0), IsJuvenile(0) {}
		void Init(void) {
			IsShadowGrow = IsSpeedBuild = IsFromInstall = IsCaptureTheFlag =
				IsInert = IsThreePoint = IsTGrowth = IsTSpread = IsFromWChat = IsJurassic = IsEasy = IsDifficult = IsMonoEnabled = IsJuvenile = 0;
		}
};
extern SpecialClass Special;

class RulesClass {
	public:
		int MaxPlayers;
		int VesselMax, UnitMax, FactoryMax, TerrainMax, TemplateMax, SmudgeMax,
			OverlayMax, InfantryMax, BulletMax, BuildingMax, AnimMax,
			AircraftMax, TriggerMax, TeamTypeMax, TeamMax, TrigTypeMax;
		int ProcessCount;
		RulesClass(void) : MaxPlayers(0), VesselMax(0), UnitMax(0), FactoryMax(0),
			TerrainMax(0), TemplateMax(0), SmudgeMax(0), OverlayMax(0),
			InfantryMax(0), BulletMax(0), BuildingMax(0), AnimMax(0),
			AircraftMax(0), TriggerMax(0), TeamTypeMax(0), TeamMax(0),
			TrigTypeMax(0), ProcessCount(0) {}
		void Process(INIClass & ini) { (void)ini; ProcessCount++; }
};
extern RulesClass Rule;

class GameOptionsClass {
	public:
		int ScoreVolume;
		int MultiScoreVolume;
		int ScenarioIndex;
		GameOptionsClass(void) : ScoreVolume(0), MultiScoreVolume(0), ScenarioIndex(0) {}
		void Load_Settings(void) {}
		void One_Time(void) { StubRecord.OneTime++; }
};
extern GameOptionsClass Options;

class IPXAddressClass {
	public:
		NetNumType Net;
		NetNodeType Node;
		IPXAddressClass(void) { memset(Net, 0, sizeof(Net)); memset(Node, 0, sizeof(Node)); }
		IPXAddressClass(NetNumType net, NetNodeType node) {
			memcpy(Net, net, sizeof(Net)); memcpy(Node, node, sizeof(Node));
		}
};
extern IPXAddressClass PlanetWestwoodIPAddress;
extern bool PlanetWestwoodIsHost;

class MessageListStub {
	public:
		void Init(int x, int y, int a, int b, int c) { (void)x; (void)y; (void)a; (void)b; (void)c; }
	public:
		int InitCount;
		int LastWidth;
		MessageListStub(void) : InitCount(0), LastWidth(0) {}
		void Init(int a, int b, int c, int d, int e, int f, int g, int h,
			int i, int j, int width) {
			(void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g;
			(void)h; (void)i; (void)j;
			InitCount++; LastWidth = width;
		}
};

struct MPlayerScoreStub {
	char Name[32];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	MPlayerScoreStub(void) : Wins(0) { Name[0] = 0; memset(Kills, 0, sizeof(Kills)); }
};

class SessionClass {
	public:
		GameType Type;
		int MaxPlayers;
		int GamesPlayed;
		int NumScores;
		int CurGame;
		MPlayerScoreStub Score[MAX_MULTI_NAMES];
		bool ObiWan;
		int ProcessTicks;
		int ProcessFrames;
		int DesiredFrameRate;
		bool Play;
		bool Record;
		bool LoadGame;
		bool Attract;
		bool IsBridge;
		bool NetStealth;
		bool NetProtect;
		int AllowSolo;
		int ModemType;
		char OptionsFile[260];
		IPXAddressClass BridgeNet;
		CCFileClass RecordFile;
		MessageListStub Messages;
		bool ScenarioIsOfficial;
		SessionClass(void) : Type(GAME_NORMAL), MaxPlayers(0), GamesPlayed(0),
			NumScores(0), CurGame(0), ObiWan(false), ProcessTicks(0),
			ProcessFrames(0), DesiredFrameRate(0), Play(false), Record(false),
			LoadGame(false), Attract(false), IsBridge(false), NetStealth(false),
			NetProtect(false), AllowSolo(0), ModemType(0), ScenarioIsOfficial(false) {
			OptionsFile[0] = 0;
		}
		void One_Time(void) { StubRecord.OneTime++; }
		void Save(CCFileClass & file) {
			int v = (int)Type;
			file.Write(&v, sizeof(v));
		}
		void Load(CCFileClass & file) {
			int v = 0;
			file.Read(&v, sizeof(v));
			Type = (GameType)v;
		}
		void Create_Connections(void) {}
		void Create_TEN_Connections(void) {}
		void Create_MPATH_Connections(void) {}
		void Read_MultiPlayer_Settings(void) {}
};
extern SessionClass Session;

class CountDownTimerClass {
	public:
		int Remaining;
		CountDownTimerClass & operator=(int v) { Remaining = v; return *this; }
		CountDownTimerClass(void) : Remaining(0) {}
		void Stop(void) { Remaining = 0; }
		void Set(int ticks, bool start) { (void)start; Remaining = ticks; }
		void Set(int ticks) { Remaining = ticks; }
		bool Time(void) { return false; }
};

class ScenarioClass {
	public:
		TheaterType Theater;
		CountDownTimerClass MissionTimer;
		DiffType CDifficulty;
		DiffType Difficulty;
		int CarryOverMoney;
		char ScenarioName[32];
		int Scenario;
		cnc_long RandomNumber;
		ScenarioClass(void) : Theater(THEATER_TEMPERATE), CDifficulty(DIFF_NORMAL),
			Difficulty(DIFF_NORMAL), CarryOverMoney(0), Scenario(0), RandomNumber(0) {
			ScenarioName[0] = 0;
		}
		void Set_Scenario_Name(char const * name) {
			if (name) strncpy(ScenarioName, name, sizeof(ScenarioName) - 1), ScenarioName[sizeof(ScenarioName) - 1] = 0;
		}
};
extern ScenarioClass Scen;

class SidebarClass {
	public:
		int ActivateCount;
		SidebarClass(void) : ActivateCount(0) {}
		void Activate(int on) { (void)on; ActivateCount++; }
};
class DisplayClass : public SidebarClass {
	public:
		int TacPixelX;
		int TacPixelY;
		int TacLeptonWidth;
		int PendingObjectPtr;
		int PendingObject;
		HousesType PendingHouse;
		GraphicBufferClass * ShadowPage;
		DisplayClass(void) : TacPixelX(0), TacPixelY(0), TacLeptonWidth(0), ShadowPage(NULL),
			PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE) {}
		void Set_Cursor_Shape(int shape) { (void)shape; }
		void Set_Default_Mouse(MouseType mouse, bool hide) { (void)mouse; (void)hide; }
		void One_Time(void) { StubRecord.OneTime++; }
		void Flag_To_Redraw(void) {}
		void Render(void) {}
		void Free_Cells(void) {}
};
extern DisplayClass Map;

class LogicClass {
	public:
		void One_Time(void) { StubRecord.OneTime++; }
};
extern LogicClass Logic;

class DoListStub {
	public:
		void Init(void) {}
};
extern DoListStub DoList;
extern DoListStub OutList;

class DDEClass {
	public:
		void Enable(void) {}
		bool Get_MPlayer_Game_Info(void) { return StubRecord.DDEInfo; }
		void Delete_MPlayer_Game_Info(void) { StubRecord.DDEInfo = false; }
};
extern DDEClass DDEServer;

class WinsockClass {
	public:
		bool Init(void) { return StubRecord.WinsockInitResult; }
		void Set_Host_Address(IPXAddressClass const & addr) { (void)addr; }
		void Start_Server(void) {}
		void Start_Client(void) {}
		bool Read(void * buf, int len) { (void)buf; (void)len; return false; }
		void Close(void) {}
};
extern WinsockClass Winsock;

class IpxClass {
	public:
		void Set_Socket(unsigned short socket) { StubRecord.SetSocketCount++; StubRecord.LastSocket = socket; }
};
extern IpxClass Ipx;

class WWKeyboardClass {
	public:
		void Clear(void) {}
		void Check(void) {}
};
extern WWKeyboardClass Kbd;
class Keyboard {
	public:
		static void Clear(void) {}
		static void Check(void) {}
};

class GadgetClass {
	public:
		static RemapControlType * SchemePtr;
		static void Set_Color_Scheme(RemapControlType * scheme) { SchemePtr = scheme; }
};
class ChronalVortexClass {
	public:
		void Stop(void) {}
		void Setup_Remap_Tables(TheaterType theater) { (void)theater; }
};
extern ChronalVortexClass ChronalVortex;

class HeapStub {
	public:
		int HeapSize;
		int SetCount;
		int ClearCount;
		HeapStub(void) : HeapSize(0), SetCount(0), ClearCount(0) {}
		void Set_Heap(int size) { HeapSize = size; SetCount++; StubRecord.HeapSet++; StubRecord.LastHeapSize = size; }
		void Clear(void) { ClearCount++; StubRecord.HeapClear++; }
};
extern HeapStub HouseTypes, BuildingTypes, AircraftTypes, InfantryTypes,
	BulletTypes, AnimTypes, UnitTypes, VesselTypes, TemplateTypes,
	TerrainTypes, OverlayTypes, SmudgeTypes;
extern HeapStub Aircraft, Anims, Buildings, Bullets, Factories, Houses,
	Infantry, Overlays, Smudges, Teams, TeamTypes, Templates, Terrains,
	Triggers, TriggerTypes, Vessels, Units;

class AircraftClass {};
class AnimClass {};
class BuildingClass {};
class BulletClass {};
class FactoryClass {};
class HouseClass {
	public:
		static void One_Time(void) { StubRecord.OneTime++; }
};
class InfantryClass {};
class OverlayClass {};
class SmudgeClass {};
class TeamClass {};
class TeamTypeClass {};
class TemplateClass {};
class TerrainClass {};
class TriggerClass {};
class TriggerTypeClass {};

template <typename T>
class CCPtr {
	public:
		static void * HeapPtr;
		static void Set_Heap(void * ptr) { HeapPtr = ptr; StubRecord.CCPtrSet++; }
};
template <typename T> void * CCPtr<T>::HeapPtr = NULL;

class ObjectTypeClass {
	public:
		static void One_Time(void) { StubRecord.OneTime++; }
};
class HouseTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class BuildingTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class AircraftTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class InfantryTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class BulletTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class AnimTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class UnitTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class VesselTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class TemplateTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class TerrainTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class OverlayTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};
class SmudgeTypeClass {
	public:
		static void Init_Heap(void) { StubRecord.InitHeap++; }
		static void One_Time(void) { StubRecord.OneTime++; }
};

class LoadOptionsClass {
	public:
		typedef enum LoadEnum { LOAD } LoadEnum;
		LoadOptionsClass(LoadEnum e) { (void)e; }
		bool Process(void) { return StubRecord.LoadOptionsResult; }
};

class WWMessageBoxClass {
	public:
		int Process(int msg, int b1 = TXT_OK, int b2 = TXT_NONE, int b3 = TXT_NONE, bool preserve = false) {
			(void)preserve;
			StubRecord.MsgBox++; StubRecord.LastMsg1 = msg;
			StubRecord.LastMsg2 = b1; StubRecord.LastMsg3 = b2;
			return StubRecord.MessageBoxResult;
		}
		int Process(char const * msg, int b1 = TXT_OK, int b2 = TXT_NONE, int b3 = TXT_NONE, bool preserve = false) {
			(void)preserve;
			StubRecord.MsgBox++; StubRecord.LastMsg1 = msg ? (int)strlen(msg) : 0;
			StubRecord.LastMsg2 = b1; StubRecord.LastMsg3 = b2;
			return StubRecord.MessageBoxResult;
		}
};
WWMessageBoxClass & WWMessageBox(void);

struct SYSTEMTIME {
	unsigned short wYear;
	unsigned short wMonth;
	unsigned short wDayOfWeek;
	unsigned short wDay;
	unsigned short wHour;
	unsigned short wMinute;
	unsigned short wSecond;
	unsigned short wMilliseconds;
};
void GetSystemTime(SYSTEMTIME * t);

class StubRandomClass {
	public:
		int ByteCount;
		int BitCount;
		cnc_long Accum;
		StubRandomClass(void) : ByteCount(0), BitCount(0), Accum(0) {}
		void Seed_Byte(int v) { ByteCount++; Accum += v; }
		void Seed_Bit(int v) { BitCount++; Accum += v; }
};
extern StubRandomClass CryptRandom;

/* Win32 surface the DVD / expansion / internet bodies reach. */
typedef void * HANDLE;
typedef void * HWND;
typedef cnc_ulong DWORD;
typedef unsigned char * LPBYTE;
typedef void * HKEY;
#define INVALID_HANDLE_VALUE ((HANDLE)(intptr_t)-1)
#define ERROR_SUCCESS 0L
#define KEY_READ 0x20019L
extern HWND MainWindow;
extern int ShowCommand;
int SetForegroundWindow(HWND hwnd);
int ShowWindow(HWND hwnd, int cmd);
int ShowCursor(bool show);

struct WIN32_FIND_DATA {
	char cFileName[260];
};
HANDLE FindFirstFile(char const * path, WIN32_FIND_DATA * data);
int FindNextFile(HANDLE handle, WIN32_FIND_DATA * data);
int FindClose(HANDLE handle);
cnc_long RegOpenKeyEx(HKEY key, char const * subkey, DWORD options, DWORD sam, HKEY * result);
cnc_long RegQueryValueEx(HKEY key, char const * name, DWORD * reserved, DWORD * type, LPBYTE data, DWORD * size);
cnc_long RegCloseKey(HKEY key);
extern HKEY HKEY_LOCAL_MACHINE;

/* Free functions the live bodies call. */
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Set_Logic_Page(int page);
void Load_Title_Screen(char const * name, GraphicBufferClass * page, unsigned char * palette);
void Load_Picture(char const * name, GraphicBufferClass & dest, GraphicBufferClass & src, PaletteClass * palette, int mode);
void Fancy_Text_Print(int text, int x, int y, RemapControlType * scheme, int color, int flags);
void Set_Font(char const * font);
void Set_Shape_Buffer(unsigned char * buffer, cnc_long size);
void Play_Movie(VQType movie, ThemeType theme, bool captions = false);
int Main_Menu(int timeout);
bool Force_CD_Available(int cd);
bool Is_Aftermath_Installed(void);
bool Is_Counterstrike_Installed(void);
bool Expansion_Dialog(bool counterstrike);
int Fetch_Difficulty(void);
int Fetch_Difficulty(bool after);
void Choose_Side(void);
bool Start_Scenario(char const * name);
GameType Select_MPlayer_Game(void);
bool Init_Network(void);
bool Remote_Connect(void);
bool Server_Remote_Connect(void);
bool Client_Remote_Connect(void);
void Read_Game_Options(char const * name);
void Emergency_Exit(int code);
void Prog_End(char const * message = NULL, bool exitflag = true);
char const * Language_Name(char const * name);
int Lepton_To_Pixel(int lepton);
int Get_Mouse_State(void);
void Set_Mouse_Cursor(int x, int y, void const * shape);
void const * Extract_Shape(void const * shapes, int index);
void WWDebugString(char const * text);
void CCDebugString(char const * text);
void Set_Logic_Page(GraphicBufferClass & page);
void Set_Palette(unsigned char * palette);
void Fade_Palette_To(unsigned char * palette, int fade, void (*callback)(void));
void Blit_Hid_Page_To_Seen_Buff(void);
void Clear_KeyBuffer(void);
extern bool AreThingiesEnabled;
cnc_long Load_Uncompress(CCFileClass file, GraphicBufferClass & uncomp_buff, GraphicBufferClass & dest_buff, void * reserved_data);
void *Load_Alloc_Data(CCFileClass file);
void *Load_Alloc_Data(RAMFileClass file);
void *Load_Alloc_Data(RawFileClass file);
void *Load_Alloc_Data(CDFileClass file);
void Play_Movie(char const * name, ThemeType theme, bool captions = false);
void Play_Movie(char const * name);
void Fancy_Text_Print(char const * fmt, int x, int y, unsigned fore, unsigned back, int flags, ...);
int Version_Number(void);
cnc_ulong timeGetTime(void);
void Wait_Vert_Blank(void);
void WWDOS_Shutdown(void);
void Read_Scenario_Descriptions(void);
void Read_MultiPlayer_Settings(void);
struct WWMouseStub {
	void Erase_Mouse(GraphicBufferClass * page, bool hide) { (void)page; (void)hide; }
};
extern WWMouseStub * WWMouse;
typedef int CELL;
extern CELL Waypoint[WAYPT_COUNT];
extern unsigned char * _ShapeBuffer;
extern int _ShapeBufferSize;
extern int ScenarioInit;
extern int SuperRecord;
extern bool NetStealth;
extern int ProcessTicks;
extern int ProcessFrames;
void Set_Scenario_Name(char * name, unsigned scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var = SCEN_VAR_NONE);
void Load_Recording_Values(void);
void Save_Recording_Values(void);
void Anim_Init(void);
void Load_Title_Page(bool visible = true);
void Check_From_WChat(char * info);
bool Determine_If_Using_DVD(void);
bool Is_DVD_Installed(void);
bool Using_DVD(void);
cnc_long Obfuscate(char const * string);
extern "C" cnc_long Calculate_CRC(void * buffer, cnc_long len);
extern int NewMaxAheadFrame1;
extern int NewMaxAheadFrame2;
extern bool Server;

/* Extern globals the live bodies read/write. */
extern bool GameActive;
extern bool Debug_Map;
extern bool Debug_Unshroud;
extern bool Debug_Flag;
extern bool Debug_Quiet;
extern bool Debug_Playtest;
extern bool RunningAsDLL;
extern bool RunningFromEditor;
extern bool MouseInstalled;
extern int Frame;
extern bool PlayerWins;
extern bool PlayerLoses;
extern bool IsTanyaDead;
extern bool SaveTanya;
extern int BuildLevel;
extern cnc_long Seed;
extern unsigned short CustomSeed;
extern HousesType Whom;
extern bool AntsEnabled;
extern bool NewUnitsEnabled;
extern bool SecretUnitsEnabled;
extern bool bAftermathMultiplayer;
extern int RequiredCD;
extern bool ScoresPresent;
extern int SampleType;
extern bool SpawnedFromWChat;
extern void const * Metal12FontPtr;
extern void const * MapFontPtr;
extern void const * Font6Ptr;
extern void const * GradFont6Ptr;
extern void const * EditorFont;
extern void const * Font8Ptr;
extern char * FontPtr;
extern void const * Font3Ptr;
extern void const * ScoreFontPtr;
extern void const * FontLEDPtr;
extern void const * VCRFontPtr;
extern void const * TypeFontPtr;

/* ---- TD (TIBERIANDAWN) globals/functions not in the RA closure ---- */
#define MAX_PLAYERS 6
#define MPLAYER_NAME_MAX 12
class MixFileClass {
	public:
		MixFileClass(char const * name) { (void)name; }
		static void const * Retrieve(char const * name);
		static void Cache(char const * name);
		static void Free_All(void);
};
struct AllSurfacesStub {
	int SurfacesRestored;
	AllSurfacesStub(void) : SurfacesRestored(0) {}
};
extern AllSurfacesStub AllSurfaces;
extern CCFileClass RecordFile;
extern ScenarioPlayerType ScenPlayer;
extern ScenarioDirType ScenDir;
extern unsigned Scenario;
extern char ScenarioName[512];
extern GameType GameToPlay;
extern ModemGameType ModemGameToPlay;
extern CommProtocolType CommProtocol;
extern int PlaybackGame;
extern int RecordGame;
extern int AllowAttract;
extern cnc_ulong FrameSendRate;
extern cnc_ulong MPlayerMaxAhead;
extern char VersionText[16];
extern void const * Green12FontPtr;
extern void const * Green12GradFontPtr;
typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	int Color;
} MPlayerScoreType;
extern char MPlayerName[MPLAYER_NAME_MAX];
extern int MPlayerGColors[6];
extern int MPlayerTColors[6];
extern int MPlayerMax;
extern int MPlayerPrefColor;
extern int MPlayerColorIdx;
extern HousesType MPlayerHouse;
extern unsigned char MPlayerLocalID;
extern int MPlayerCount;
extern int MPlayerBases;
extern int MPlayerCredits;
extern int MPlayerTiberium;
extern int MPlayerGoodies;
extern int MPlayerGhosts;
extern int MPlayerSolo;
extern int MPlayerUnitCount;
extern int MPlayerCountMin[2];
extern int MPlayerCountMax[2];
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern char MPlayerGameName[MPLAYER_NAME_MAX];
extern int MPlayerBlitz;
extern int MPlayerObiWan;
extern MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
extern int MPlayerGamesPlayed;
extern int MPlayerNumScores;
extern int MPlayerWinner;
extern int MPlayerCurGame;
extern bool GameInFocus;
extern bool BreakoutAllowed;
extern int DesiredFrameRate;
extern int CarryOverMoney;
extern bool IsV107;
extern int IsBridge;
extern bool NetProtect;
extern bool MMXAvailable;
extern IPXAddressClass BridgeNet;
extern MessageListStub Messages;
bool Key_Down(int key);
HANDLE LoadLibrary(char const * name);
void Mono_Clear_Screen(void);
class MonoClass {
	public:
		static bool Is_Enabled(void);
		static void Enable(void);
};
class CCMessageBox {
	public:
		int Process(char const * text, int button) { (void)text; (void)button; return(0); }
		int Process(int text, int button) { (void)text; (void)button; return(0); }
};
typedef struct {
	DWORD dwLength;
	DWORD dwMemoryLoad;
	DWORD dwTotalPhys;
	DWORD dwAvailPhys;
	DWORD dwTotalPageFile;
	DWORD dwAvailPageFile;
	DWORD dwTotalVirtual;
	DWORD dwAvailVirtual;
	DWORD dwAvailExtendedVirtual;
} MEMORYSTATUS;
void GlobalMemoryStatus(MEMORYSTATUS * status);

#endif
