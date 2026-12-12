#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/SESSION.CPP (cnc_session): the reached
// slice of the multiplayer session model -- SessionClass fields
// (shipped SESSION.H), scripted Pipe/Straw/CCFile byte streams,
// a scripted INI table and *.PKT/*.MPR directory scan, house /
// player pointers for Am_I_Master, the trap-object trackers, and
// the MultiMission list entry (ctor/setters/Draw_It).
//
// Shipped-build gates reproduced here (REDALERT/DEFINES.H):
// FIXIT_MULTI_SAVE, FIXIT_CSII and FIXIT_VERSION_3 are defined;
// TEN and MPATH are 0, so the TEN/MPATH connection builders and
// fields are compiled out. Read_MultiPlayer_Settings is `#if (0)`
// and Write_MultiPlayer_Settings is `#ifdef NEVER` + `#if (0)` in
// the shipped source, so both are empty in the shipped build;
// Compute_Unique_ID returns 1 with the rest `#if (0)`;
// Create_Connections' body is `#if (0)`. Those dead regions need
// no closure. sessionstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef SESSIONSTUB_H
#define SESSIONSTUB_H

#define FIXIT_MULTI_SAVE 1
#define FIXIT_CSII 1
#define FIXIT_VERSION_3 1
#define TEN 0
#define MPATH 0

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) ((int)(sizeof(a) / sizeof(a[0])))
#endif

#define _MAX_FNAME 8
#define _MAX_EXT 4
#define _MAX_PATH 260
#define MPLAYER_NAME_MAX 12
#define MAX_MESSAGE_LENGTH 128
#define DESCRIP_MAX 44
#define MAX_MULTI_NAMES 8
#define MAX_MULTI_GAMES 4
#define DEFAULT_FRAME_SEND_RATE 3
#define MAX_IPX_PACKET_SIZE 528
#define CWAITSTRBUF_MAX 16
#define INITSTRBUF_MAX 41
#define MODEM_NAME_MAX 63
#define PORTBUF_MAX 64
#define TARGET_NONE 0
#define TBLACK 0

typedef cnc_long COORDINATE;
typedef cnc_long TARGET;
typedef int CELL;

typedef enum GameEnum {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_SKIRMISH, GAME_TEN, GAME_MPATH, GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum CommProtocolEnum {
	COMM_PROTOCOL_SINGLE_E_COMP,
	COMM_PROTOCOL_MULTI_E_COMP,
	DEFAULT_COMM_PROTOCOL = COMM_PROTOCOL_MULTI_E_COMP
} CommProtocolType;

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST = HOUSE_SPAIN
} HousesType;

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1, PCOLOR_GOLD, PCOLOR_LTBLUE, PCOLOR_RED, PCOLOR_GREEN,
	PCOLOR_ORANGE, PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN, PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE, PCOLOR_DIALOG_BLUE, PCOLOR_COUNT, PCOLOR_FIRST = 0,
	PCOLOR_LAST = PCOLOR_COUNT - 1
} PlayerColorType;

typedef enum DialMethodType {
	DIAL_TOUCH_TONE = 0, DIAL_PULSE, DIAL_METHODS
} DialMethodType;

typedef enum CallWaitStringType {
	CALL_WAIT_TONE_1 = 0, CALL_WAIT_TONE_2, CALL_WAIT_PULSE, CALL_WAIT_CUSTOM,
	CALL_WAIT_STRINGS_NUM
} CallWaitStringType;

typedef enum ModemGameType {
	MODEM_NULL_HOST = 0, MODEM_NULL_JOIN, MODEM_DIALER, MODEM_ANSWERER
} ModemGameType;

// Stub-local RTTI ids (distinct values; both sides share this header).
enum {
	RTTI_NONE_STUB = -1,
	RTTI_AIRCRAFT_STUB = 1, RTTI_ANIM_STUB = 2, RTTI_BUILDING_STUB = 3,
	RTTI_BULLET_STUB = 4, RTTI_INFANTRY_STUB = 5, RTTI_UNIT_STUB = 6
};
typedef int RTTIType;
#define RTTI_NONE ((RTTIType)RTTI_NONE_STUB)
#define RTTI_AIRCRAFT ((RTTIType)RTTI_AIRCRAFT_STUB)
#define RTTI_ANIM ((RTTIType)RTTI_ANIM_STUB)
#define RTTI_BUILDING ((RTTIType)RTTI_BUILDING_STUB)
#define RTTI_BULLET ((RTTIType)RTTI_BULLET_STUB)
#define RTTI_INFANTRY ((RTTIType)RTTI_INFANTRY_STUB)
#define RTTI_UNIT ((RTTIType)RTTI_UNIT_STUB)

typedef enum TextPrintType : unsigned short {
	TPF_8POINT_T = 0x0002, TPF_6PT_GRAD = 0x0006, TPF_EFNT = 0x0009,
	TPF_MEDIUM_COLOR = 0x1000, TPF_BRIGHT_COLOR = 0x2000, TPF_USE_GRAD_PAL = 0x4000
} TextPrintType;
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return ((TextPrintType)((unsigned short)a | (unsigned short)b));
}

inline char *_strlwr(char *s)
{
	for (char *p = s; *p; p++) *p = (char)tolower((unsigned char)*p);
	return s;
}

// WIN32 directory scan surface (scripted in the stub TU).
typedef cnc_ulong DWORD;
typedef void *HANDLE;
#define INVALID_HANDLE_VALUE ((HANDLE)(cnc_long)-1)
#define FILE_ATTRIBUTE_DIRECTORY 0x00000010
#define FILE_ATTRIBUTE_HIDDEN 0x00000002
#define FILE_ATTRIBUTE_SYSTEM 0x00000004
#define FILE_ATTRIBUTE_TEMPORARY 0x00000100
typedef struct {
	DWORD dwFileAttributes;
	DWORD dwReserved;
	char cFileName[260];
	char cAlternateFileName[260];
} WIN32_FIND_DATA;
HANDLE FindFirstFile(const char *pattern, WIN32_FIND_DATA *block);
int FindNextFile(HANDLE handle, WIN32_FIND_DATA *block);

// VECTOR.H reached surface: fixed backing store (the unit never
// reaches Resize; Add/Count/Clear/operator[] are observable).
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {}
		int Add(T const &object)
		{
			if (ActiveCount >= 64) return (false);
			Items[ActiveCount++] = object;
			return (true);
		}
		void Clear(void) { ActiveCount = 0; }
		int Count(void) const { return (ActiveCount); }
		T &operator[](int index) { return (Items[index]); }
		T const &operator[](int index) const { return (Items[index]); }
	private:
		T Items[64];
		int ActiveCount;
};

class IPXAddressClass {
	public:
		int Dummy;
		IPXAddressClass(void) : Dummy(0) {}
};
class MessageListClass {
};
class SpecialClass {
};

typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	PlayerColorType Color;
} MPlayerScoreType;

typedef struct {
	int Port;
	int IRQ;
	int Baud;
	DialMethodType DialMethod;
	int InitStringIndex;
	int CallWaitStringIndex;
	char CallWaitString[CWAITSTRBUF_MAX];
	bool Compression;
	bool ErrorCorrection;
	bool HardwareFlowControl;
	char ModemName[MODEM_NAME_MAX];
} SerialSettingsType;

// Flattened stub node: the shipped union members are never touched
// by live code (Save/Load treat nodes as opaque byte blobs).
typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Address;
	int House;
	int Color;
	int ID;
	int ProcessTime;
	cnc_ulong LastTime;
	unsigned char IsOpen;
} NodeNameType;

typedef struct {
	int Command;
	char Name[MPLAYER_NAME_MAX];
} GlobalPacketType;

typedef struct {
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

class PhoneEntryClass {
	public:
		char Name[64];
		char Number[64];
		SerialSettingsType Settings;
		PhoneEntryClass(void) { Name[0] = 0; Number[0] = 0; memset(&Settings, 0, sizeof(Settings)); }
};

class CellClass {
	public:
		int Idx;
		CellClass(void) : Idx(0) {}
};

// Trap-object tracker element classes.
class AircraftClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		AircraftClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};
class AnimClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		AnimClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};
class BuildingClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		BuildingClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};
class BulletClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		BulletClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};
class InfantryClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		InfantryClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};
class UnitClass {
	public:
		COORDINATE Coord;
		cnc_long TargetVal;
		UnitClass(void) : Coord(0), TargetVal(0) {}
		TARGET As_Target(void) const { return (TARGET)TargetVal; }
};

template<class T>
class TrapTrackerClass {
	public:
		T Items[8];
		int Count_;
		TrapTrackerClass(void) : Count_(0) {}
		int Count(void) const { return (Count_); }
		T Ptr(int index) { return (Items[index]); }
		T Raw_Ptr(int index) { return (Items[index]); }
};
extern TrapTrackerClass<AircraftClass *> Aircraft;
extern TrapTrackerClass<AnimClass *> Anims;
extern TrapTrackerClass<BuildingClass *> Buildings;
extern TrapTrackerClass<BulletClass *> Bullets;
extern TrapTrackerClass<InfantryClass *> Infantry;
extern TrapTrackerClass<UnitClass *> Units;

typedef struct {
	union {
		AircraftClass *Aircraft;
		AnimClass *Anim;
		BuildingClass *Building;
		BulletClass *Bullet;
		InfantryClass *Infantry;
		UnitClass *Unit;
		void *All;
	} Ptr;
} TrapObjectType;

class RemapControlType {
	public:
		int Shadow;
		RemapControlType(void) : Shadow(0) {}
};
extern RemapControlType ColorRemaps[16];

class GadgetClass {
	public:
		static RemapControlType *Get_Color_Scheme(void);
};
class GraphicPageClass {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
};
extern GraphicPageClass *LogicPage;

void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, int width,
	int const *tabs);

class Pipe {
	public:
		int Put(void const *data, int size);
};
class Straw {
	public:
		int Get(void *data, int size);
};
class CCFileClass {
	public:
		char Name[64];
		CCFileClass(void) { Name[0] = 0; }
		CCFileClass(char const *name) { Set_Name(name); }
		void Set_Name(char const *name);
		bool Is_Available(void) const;
		int Read(void *data, int size);
		int Write(void const *data, int size);
};

class INIClass {
	public:
		char FileName[64];
		INIClass(void) { FileName[0] = 0; }
		bool Load(CCFileClass &file);
		int Entry_Count(char const *section) const;
		char const *Get_Entry(char const *section, int index) const;
		void Get_String(char const *section, char const *key, char const *def,
			char *buf, int size) const;
		bool Get_Bool(char const *section, char const *key, bool def) const;
};

class HouseClass {
	public:
		bool IsHuman;
		HouseClass(void) : IsHuman(false) {}
		static HouseClass *As_Pointer(int house);
};
extern HouseClass *PlayerPtr;

class MultiMission {
	public:
		MultiMission(char const *filename = NULL, char const *description = NULL,
			char const *digest = NULL, bool official = true, bool expansion = false);
		void Set_Description(char const *description);
		void Set_Filename(char const *filename);
		void Set_Digest(char const *digest);
		void Set_Official(bool official);
		void Set_Expansion(bool expansion);
		void Draw_It(int index, int x, int y, int width, int height,
			bool selected, TextPrintType flags) const;
		char const *Description(void) const { return (ScenarioDescription); }
		char const *Get_Filename(void) const { return (Filename); }
		char const *Get_Digest(void) const { return (Digest); }
		bool Get_Official(void) { return (IsOfficial); }
		bool Get_Expansion(void) { return (IsExpansion); }
	private:
		char ScenarioDescription[DESCRIP_MAX];
		char Filename[_MAX_FNAME + _MAX_EXT];
		char Digest[32];
		bool IsOfficial;
		bool IsExpansion;
};

class SessionClass {
	public:
		SessionClass(void);
		~SessionClass(void);
		void One_Time(void);
		void Init(void);
		void Read_MultiPlayer_Settings(void);
		void Write_MultiPlayer_Settings(void);
		void Read_Scenario_Descriptions(void);
		void Free_Scenario_Descriptions(void);
		int Create_Connections(void);
		bool Am_I_Master(void);
		cnc_ulong Compute_Unique_ID(void);
		int Save(Pipe &file) const;
		int Load(Straw &file);
		int Save(CCFileClass &file);
		int Load(CCFileClass &file);
		void Trap_Object(void);

		GameType Type;
		CommProtocolType CommProtocol;
		GameOptionsType Options;
		cnc_ulong UniqueID;
		char Handle[MPLAYER_NAME_MAX];
		PlayerColorType PrefColor;
		PlayerColorType ColorIdx;
		HousesType House;
		int ObiWan;
		int Solo;
		int MaxPlayers;
		int NumPlayers;
		cnc_ulong MaxAhead;
		cnc_ulong FrameSendRate;
		int DesiredFrameRate;
		int ProcessTimer;
		int ProcessTicks;
		int ProcessFrames;
		int LoadGame;
		int EmergencySave;
		DynamicVectorClass<MultiMission *> Scenarios;
		char ScenarioFileName[_MAX_FNAME + _MAX_EXT + 1];
		char ScenarioDigest[32];
		unsigned int ScenarioFileLength;
		bool ScenarioIsOfficial;
		char ScenarioRequests[20];
		int RequestCount;
		IPXAddressClass HostAddress;
		MessageListClass Messages;
		IPXAddressClass MessageAddress;
		char LastMessage[MAX_MESSAGE_LENGTH];
		unsigned int WWChat;
		MPlayerScoreType Score[MAX_MULTI_NAMES];
		int GamesPlayed;
		int NumScores;
		int Winner;
		int CurGame;
		static char Descriptions[100][40];
		static int CountMin[2];
		static int CountMax[2];
		static char *GlobalPacketNames[];
		static char *SerialPacketNames[];
		CCFileClass RecordFile;
		unsigned int Record;
		unsigned int Play;
		unsigned int Attract;
		int IsBridge;
		IPXAddressClass BridgeNet;
		bool NetStealth;
		bool NetProtect;
		bool NetOpen;
		char GameName[MPLAYER_NAME_MAX];
		GlobalPacketType GPacket;
		int GPacketlen;
		IPXAddressClass GAddress;
		unsigned short GProductID;
		char MetaPacket[MAX_IPX_PACKET_SIZE];
		int MetaSize;
		DynamicVectorClass<NodeNameType *> Games;
		DynamicVectorClass<NodeNameType *> Players;
		DynamicVectorClass<NodeNameType *> Chat;
		unsigned int ModemService;
		int CurPhoneIdx;
		SerialSettingsType SerialDefaults;
		ModemGameType ModemType;
		DynamicVectorClass<PhoneEntryClass *> PhoneBook;
		DynamicVectorClass<char *> InitStrings;
		static char *DialMethodCheck[DIAL_METHODS];
		static char *CallWaitStrings[CALL_WAIT_STRINGS_NUM];
		cnc_long TrapFrame;
		RTTIType TrapObjType;
		TrapObjectType TrapObject;
		COORDINATE TrapCoord;
		TARGET TrapTarget;
		CellClass *TrapCell;
		int TrapCheckHeap;
		cnc_long TrapPrintCRC;
};
extern SessionClass Session;

bool Is_Mission_Counterstrike(char *file_name);
bool Is_Mission_Aftermath(char *file_name);
bool Is_Mission_126x126(char *file_name);
bool Is_Counterstrike_Installed(void);
bool Is_Aftermath_Installed(void);

struct SessionStubRecord {
	int PipePutCalls;
	int PipeLen;
	unsigned char PipeData[2048];
	int StrawGetCalls;
	int StrawPos;
	int StrawLen;
	unsigned char StrawData[2048];
	int FileWriteCalls;
	int FileWriteLen;
	unsigned char FileWriteData[2048];
	int FileReadCalls;
	int FileReadPos;
	int FileReadLen;
	unsigned char FileReadData[2048];
	int CCFileCtorCalls;
	int CCFileIsAvailableCalls;
	char LastCCFileName[64];
	int IniLoadCalls;
	char LastIniFile[64];
	int FindFirstCalls;
	int FindNextCalls;
	char LastFindPattern[32];
	int CounterstrikeInstalled;
	int AftermathInstalled;
	int CSInstalledCalls;
	int AMInstalledCalls;
	int HouseAsPointerCalls;
	int LastHouseArg;
	int FillRectCalls;
	int LastFillX1;
	int LastFillY1;
	int LastFillX2;
	int LastFillY2;
	int LastFillColor;
	int ClipTextCalls;
	int LastClipX;
	int LastClipY;
	int LastClipBack;
	int LastClipFlags;
	int LastClipWidth;
	int LastClipSchemeShadow;
	char LastClipText[128];
	int GetColorSchemeCalls;
	int MultiMissionCtorCalls;
};

#ifdef __cplusplus
extern "C" {
#endif
struct SessionStubRecord *CNC_SESSION_Record_Get(void);
void CNC_SESSION_Record_Reset(void);
void CNC_SESSION_Ini_Set(char const *file, char const *section, char const *key, char const *value);
void CNC_SESSION_File_Set(char const *name, int available);
void CNC_SESSION_Find_Add(char const *pattern, char const *filename, char const *altname);
void CNC_SESSION_Straw_Set(char const *data, int len);
void CNC_SESSION_FileRead_Set(char const *data, int len);
void CNC_SESSION_Counterstrike_Set(int value);
void CNC_SESSION_Aftermath_Set(int value);
void CNC_SESSION_House_Set(int idx, int is_human);
void CNC_SESSION_Player_Set(int idx);
void CNC_SESSION_SessionMaxPlayers_Set(int value);
void CNC_SESSION_TrapObject_Set(int tracker, int idx, long long coord, long long target);
void CNC_SESSION_TrapCount_Set(int tracker, int count);
#ifdef __cplusplus
}
#endif

#endif
