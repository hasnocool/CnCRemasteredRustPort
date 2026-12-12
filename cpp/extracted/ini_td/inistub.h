#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/INI.CPP` needs from the umbrella `function.h`.
//
// Measured (`tools/measure_units.py --defines shipped
// TIBERIANDAWN/INI.CPP`): 1060 own live lines. The shipped build pins
// `USE_RA_AI`, `NEWMENU` and `CHEAT_KEYS` (`TIBERIANDAWN/DEFINES.H:58,73,88`)
// and does not define `DEMO` or `OBSOLETE`; those pins live here so the
// extraction is the shipped translation unit, and the compiled-out halves
// (the `#ifndef USE_RA_AI` MCV/blitz blocks, the `#ifdef OBSOLETE` player
// block) stay out exactly as shipped.
//
// Spellings pinned at shipped width: CELL the signed short, COORDINATE the
// shipped Win32 32-bit `unsigned long`, FacingType/HousesType/
// ScenarioPlayerType/ScenarioDirType/ScenarioVarType the signed-char enums,
// GameType/DiffType the unsigned-char enums, ThemeType the signed char,
// the 64x64 TD map (`MAP_CELL_MAX_X_BITS/Y_BITS` are 6). Only the
// enumerators the live lines reach are pinned where a full shipped list
// would be dead weight (StructType, MissionType, EventType, RTTIType);
// their values are the shipped ones.
//
// The inline helpers are shipped bodies: Cell_X/Cell_Y/XY_Cell/
// Cell_Coord (FUNCTION.H:743-757, Cell_Coord re-spelled in arithmetic over
// its MAKE_LONG form), Distance(CELL,CELL) (FUNCTION.H:928), Add_CRC
// (QUEUE.CPP:3402), Cardinal_To_Fixed/Fixed_To_Cardinal (COORD.CPP:313 and
// the asm it documents, re-spelled as the integer expressions they are),
// MPlayerID_To_HousesType/ColorIndex (REAL.H).
//
// The deliberate seams (harness recorders, identical on both sides):
// the Read_INI/Write_INI/Read_Binary family records calls instead of
// walking real object heaps; the object heaps (Units/Infantry/Buildings)
// are harness-filled recorder arrays -- shipped ctors register there and
// shipped dtors unregister, and neither half is reproduced (the created
// Unit/Infantry objects are logged instead, and delete through the
// de-virtualised TechnoClass* frees without a derived destructor, the
// event_td precedent); CCFileClass reads/writes a harness file registry;
// the WWGet/WWWrite profile functions are real line parsers over the
// caller's buffer (shipped semantics for the reached shapes); IRandom is
// a seeded LCG recorder (shipped Random_Pick forwards to IRandom, whose
// MT stream is game state, not unit logic); Clear_Scenario/Fixup_Scenario/
// Force_CD_Available/Prog_End/GlyphX_*/Call_Back record and return
// harness-set answers. `inistub.cpp` defines the state for the C++ side;
// `tools/patch_ini_td_output.py` defines the identical state in Rust.
#ifndef INISTUB_H
#define INISTUB_H

#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>

/* Shipped build pins (DEFINES.H:58,73,88; DEMO/OBSOLETE stay undefined). */
#define USE_RA_AI
#define NEWMENU
#define CHEAT_KEYS

#ifndef _MAX_FNAME
#define _MAX_FNAME 13
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 5
#endif

#define MAP_CELL_W		64
#define MAP_CELL_H		64
#define MAP_CELL_TOTAL	(MAP_CELL_W * MAP_CELL_H)
#define MAX_PLAYERS		6
#define MPLAYER_NAME_MAX	12
#define WAYPT_COUNT		28

typedef signed short CELL;
typedef unsigned int COORDINATE;	/* shipped Win32 unsigned long */

typedef enum FacingType : char {
	FACING_NONE = -1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST = 0
} FacingType;

typedef enum DirType {
	DIR_N = 0,
	DIR_NE = 1 << 5,
	DIR_E = 2 << 5,
	DIR_SE = 3 << 5,
	DIR_S = 4 << 5,
	DIR_SW = 5 << 5,
	DIR_W = 6 << 5,
	DIR_NW = 7 << 5,
	DIR_MAX = 255
} DirType;

typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_COUNT,
	HOUSE_FIRST = HOUSE_GOOD
} HousesType;

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_GDI,
	SCEN_PLAYER_NOD,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirType : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef enum GameType : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum ThemeType : char {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_AIRSTRIKE = 0
} ThemeType;

typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,
	DIFF_COUNT,
	DIFF_FIRST = 0
} DiffType;

typedef enum PlayerColorType : char {
	REMAP_NONE = -1,
	REMAP_GOLD,
	REMAP_FIRST = REMAP_GOLD,
	REMAP_LTBLUE,
	REMAP_RED,
	REMAP_GREEN,
	REMAP_ORANGE,
	REMAP_BLUE,
	REMAP_LAST = REMAP_BLUE,
	REMAP_COUNT
} PlayerColorType;

typedef enum LandType : unsigned char {
	LAND_CLEAR,
	LAND_ROAD,
	LAND_WATER,
	LAND_ROCK,
	LAND_WALL,
	LAND_TIBERIUM,
	LAND_BEACH,
	LAND_COUNT
} LandType;

/* Only the reached enumerators, at shipped values (DEFINES.H StructType). */
typedef enum StructType : char {
	STRUCT_NONE = -1,
	STRUCT_RADAR = 4
} StructType;

typedef enum UnitType : char {
	UNIT_NONE = -1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_LTANK,
	UNIT_STANK,
	UNIT_FTANK,
	UNIT_VICE,
	UNIT_APC,
	UNIT_MLRS,
	UNIT_JEEP,
	UNIT_BUGGY,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MSAM,
	UNIT_HOVER,
	UNIT_MHQ,
	UNIT_GUNBOAT,
	UNIT_MCV,
	UNIT_BIKE,
	UNIT_TRIC,
	UNIT_TREX,
	UNIT_RAPT,
	UNIT_STEG,
	UNIT_COUNT,
	UNIT_FIRST = 0
} UnitType;

typedef enum InfantryType : char {
	INFANTRY_NONE = -1,
	INFANTRY_E1,
	INFANTRY_E2,
	INFANTRY_E3,
	INFANTRY_E4,
	INFANTRY_E5,
	INFANTRY_E7,
	INFANTRY_RAMBO,
	INFANTRY_C1,
	INFANTRY_C2,
	INFANTRY_C3,
	INFANTRY_C4,
	INFANTRY_C5,
	INFANTRY_C6,
	INFANTRY_C7,
	INFANTRY_C8,
	INFANTRY_C9,
	INFANTRY_C10,
	INFANTRY_MOEBIUS,
	INFANTRY_DELPHI,
	INFANTRY_CHAN,
	INFANTRY_COUNT,
	INFANTRY_FIRST = 0
} InfantryType;

typedef enum MissionType : char {
	MISSION_NONE = -1,
	MISSION_SLEEP,
	MISSION_ATTACK,
	MISSION_MOVE,
	MISSION_RETREAT,
	MISSION_GUARD,
	MISSION_STICKY,
	MISSION_ENTER,
	MISSION_CAPTURE,
	MISSION_HARVEST,
	MISSION_GUARD_AREA,
	MISSION_COUNT
} MissionType;

typedef enum EventType : char {
	EVENT_NONE = -1,
	EVENT_PLAYER_ENTERED = 0,
	EVENT_COUNT
} EventType;

typedef enum RTTIType {
	RTTI_NONE = 0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_COUNT
} RTTIType;

/* The shipped headers carry these commented out (DEFINES.H); Watcom
** accepted enum increment, clang needs the operators spelled. */
inline FacingType &operator ++(FacingType &v) { v = (FacingType)((int)v + 1); return (v); }
inline FacingType operator ++(FacingType &v, int) { FacingType old = v; v = (FacingType)((int)v + 1); return (old); }
inline HousesType &operator ++(HousesType &v) { v = (HousesType)((int)v + 1); return (v); }
inline HousesType operator ++(HousesType &v, int) { HousesType old = v; v = (HousesType)((int)v + 1); return (old); }
inline ScenarioVarType &operator ++(ScenarioVarType &v) { v = (ScenarioVarType)((int)v + 1); return (v); }
inline ScenarioVarType operator ++(ScenarioVarType &v, int) { ScenarioVarType old = v; v = (ScenarioVarType)((int)v + 1); return (old); }

/* FUNCTION.H:743-748, verbatim (Cell_Y carries no mask, as shipped). */
inline CELL XY_Cell(int x, int y) { return ((CELL)(((y) << 6) | (x))); }
inline int Cell_X(CELL cell) { return ((int)(((unsigned)cell) & 0x3F)); }
inline int Cell_Y(CELL cell) { return ((int)(((unsigned)cell) >> 6)); }

/* FUNCTION.H:757 Cell_Coord, its MAKE_LONG form spelled in arithmetic:
** low word (X<<8)|0x80, high word (Y<<8)|0x80 (lepton centre 0x80). */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int low = (unsigned int)(((((int)cell & 0x003F) << 1) + 1) << 7);
	unsigned int high = (unsigned int)(((int)cell & 0x0FC0) << 2) | 0x80u;
	return ((COORDINATE)((high << 16) | low));
}
inline CELL Coord_Cell(COORDINATE coord)
{
	return ((CELL)(((coord >> 8) & 0x3F) | (((coord >> 24) & 0x3F) << 6)));
}

/* FUNCTION.H:928-941, the shipped Dragon Strike cell distance. */
inline int Distance(CELL coord1, CELL coord2)
{
	int diff1, diff2;
	diff1 = Cell_Y(coord1) - Cell_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Cell_X(coord1) - Cell_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return (diff1 + (diff2 >> 1));
	}
	return (diff2 + (diff1 >> 1));
}

/* QUEUE.CPP:3402-3418, verbatim. */
inline void Add_CRC(cnc_ulong *crc, cnc_ulong val)
{
	int hibit;
	if ((*crc) & 0x80000000UL) {
		hibit = 1;
	} else {
		hibit = 0;
	}
	(*crc) <<= 1;
	(*crc) += val;
	(*crc) += hibit;
}

/* COORD.CPP:313 Cardinal_To_Fixed and the Fixed_To_Cardinal asm below it,
** re-spelled as the 16-bit integer expressions the shipped instructions
** compute: (cardinal<<8)/base truncated to 16 bits (0xFFFF when base is
** 0); Fixed_To_Cardinal adds 0x80 to the 32-bit product and returns
** 0xFFFF when the product's top byte is set, else bits 8..23. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base) {
		return ((unsigned)(((cardinal << 8) / base) & 0xFFFF));
	}
	return (0xFFFF);
}
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	cnc_ulong temp = (cnc_ulong)(base * fixed) + 0x80UL;
	if (((temp >> 24) & 0xFF) != 0) {
		return (0xFFFF);
	}
	return ((unsigned)((temp >> 8) & 0xFFFF));
}

#ifndef MIN
#define MIN(a, b) (((a) < (b)) ? (a) : (b))
#endif

/* REAL.H, verbatim. */
inline PlayerColorType MPlayerID_To_ColorIndex(unsigned short id) { return ((PlayerColorType)(id >> 4)); }
inline HousesType MPlayerID_To_HousesType(unsigned short id) { return ((HousesType)(id & 0x000F)); }

inline char *Add_Long_To_Pointer(void *ptr, cnc_long off)
{
	return (((char *)ptr) + off);
}

inline int _stricmp(char const *a, char const *b)
{
	for (;;) {
		int ca = (unsigned char)*a;
		int cb = (unsigned char)*b;
		if (ca >= 'A' && ca <= 'Z') ca += 32;
		if (cb >= 'A' && cb <= 'Z') cb += 32;
		if (ca != cb) return (ca - cb);
		if (ca == 0) return (0);
		a++;
		b++;
	}
}

/* Recorder RNG: shipped Random_Pick forwards to IRandom (REAL.H:757). */
extern unsigned int CNC_Ini_RandomState;
extern int CNC_Ini_RandomCalls;

inline int IRandom(int low, int high)
{
	unsigned int r;
	CNC_Ini_RandomState = CNC_Ini_RandomState * 1103515245u + 12345u;
	CNC_Ini_RandomCalls++;
	r = (CNC_Ini_RandomState >> 16) & 0x7FFFu;
	if (high <= low) return (low);
	return (low + (int)(r % (unsigned int)(high - low + 1)));
}
inline int Random_Pick(int low, int high) { return (IRandom(low, high)); }
inline PlayerColorType Random_Pick(PlayerColorType low, PlayerColorType high)
{
	return ((PlayerColorType)IRandom((int)low, (int)high));
}

/* ------------------------------------------------------------------ */
/* Recorder state (see the header note).                              */
/* ------------------------------------------------------------------ */
extern bool CNC_Ini_UnlimboResult;
extern bool CNC_Ini_ForceCDResult;
extern bool CNC_Ini_MapReadBinaryResult;
extern bool CNC_Ini_MapReadBinaryFileResult;
extern bool CNC_Ini_InRadarResult;
extern ThemeType CNC_Ini_ThemeFromName;
extern HousesType CNC_Ini_HouseFromNameResult;
extern int CNC_Ini_ClearScenarioCalls;
extern int CNC_Ini_FixupScenarioCalls;
extern int CNC_Ini_ForceCDCalls;
extern int CNC_Ini_ForceCDLastArg;
extern int CNC_Ini_ProgEndCalls;
extern char CNC_Ini_ProgEndLast[128];
extern int CNC_Ini_DebugPrintCalls;
extern char CNC_Ini_DebugPrintLast[128];
extern int CNC_Ini_GlyphXAssignCalls;
extern int CNC_Ini_CallBackCalls;
extern int CNC_Ini_ThemeFromNameCalls;
extern char CNC_Ini_ThemeFromNameLast[64];
extern char CNC_Ini_ThemeBaseName[64];
extern int CNC_Ini_HouseFromNameCalls;
extern char CNC_Ini_HouseFromNameLast[64];
extern unsigned int CNC_Ini_ReadINIMask;
extern int CNC_Ini_ReadINITotal;
extern unsigned int CNC_Ini_WriteINIMask;
extern int CNC_Ini_WriteINITotal;
extern int CNC_Ini_MapReadBinaryCalls;
extern int CNC_Ini_MapReadBinaryFileCalls;
extern int CNC_Ini_MapWriteBinaryCalls;
extern int CNC_Ini_MapOverpassCalls;
extern int CNC_Ini_MapPlaceCrateCalls;
extern int CNC_Ini_ObjectsCreated;
extern int CNC_Ini_TriggerCreated;

#define CNC_INI_READ_TEAMTYPE	(1u << 0)
#define CNC_INI_READ_HOUSE		(1u << 1)
#define CNC_INI_READ_TRIGGER	(1u << 2)
#define CNC_INI_READ_MAP		(1u << 3)
#define CNC_INI_READ_TEMPLATE	(1u << 4)
#define CNC_INI_READ_TERRAIN	(1u << 5)
#define CNC_INI_READ_UNIT		(1u << 6)
#define CNC_INI_READ_AIRCRAFT	(1u << 7)
#define CNC_INI_READ_INFANTRY	(1u << 8)
#define CNC_INI_READ_BUILDING	(1u << 9)
#define CNC_INI_READ_BASE		(1u << 10)
#define CNC_INI_READ_OVERLAY	(1u << 11)
#define CNC_INI_READ_SMUDGE	(1u << 12)
#define CNC_INI_WRITE_TEAMTYPE	(1u << 0)
#define CNC_INI_WRITE_TRIGGER	(1u << 1)
#define CNC_INI_WRITE_MAP		(1u << 2)
#define CNC_INI_WRITE_HOUSE		(1u << 3)
#define CNC_INI_WRITE_UNIT		(1u << 4)
#define CNC_INI_WRITE_INFANTRY	(1u << 5)
#define CNC_INI_WRITE_BUILDING	(1u << 6)
#define CNC_INI_WRITE_TERRAIN	(1u << 7)
#define CNC_INI_WRITE_OVERLAY	(1u << 8)
#define CNC_INI_WRITE_SMUDGE	(1u << 9)
#define CNC_INI_WRITE_BASE		(1u << 10)

inline void CNC_Ini_RecordRead(unsigned int bit)
{
	CNC_Ini_ReadINIMask |= bit;
	CNC_Ini_ReadINITotal++;
}
inline void CNC_Ini_RecordWrite(unsigned int bit)
{
	CNC_Ini_WriteINIMask |= bit;
	CNC_Ini_WriteINITotal++;
}

/* Free-function recorders the unit calls. */
inline void Clear_Scenario(void) { CNC_Ini_ClearScenarioCalls++; }
inline void Fixup_Scenario(void) { CNC_Ini_FixupScenarioCalls++; }
inline bool Force_CD_Available(int cd)
{
	CNC_Ini_ForceCDCalls++;
	CNC_Ini_ForceCDLastArg = cd;
	return (CNC_Ini_ForceCDResult);
}
inline void Prog_End(char const *msg, bool /*unused*/)
{
	CNC_Ini_ProgEndCalls++;
	strncpy(CNC_Ini_ProgEndLast, msg ? msg : "", sizeof(CNC_Ini_ProgEndLast) - 1);
	CNC_Ini_ProgEndLast[sizeof(CNC_Ini_ProgEndLast) - 1] = '\0';
}
inline void GlyphX_Debug_Print(char const *msg)
{
	CNC_Ini_DebugPrintCalls++;
	strncpy(CNC_Ini_DebugPrintLast, msg ? msg : "", sizeof(CNC_Ini_DebugPrintLast) - 1);
	CNC_Ini_DebugPrintLast[sizeof(CNC_Ini_DebugPrintLast) - 1] = '\0';
}
inline void GlyphX_Assign_Houses(void) { CNC_Ini_GlyphXAssignCalls++; }
inline void Call_Back(void) { CNC_Ini_CallBackCalls++; }

/* ------------------------------------------------------------------ */
/* INI profile access over a caller buffer (shipped semantics for     */
/* the reached shapes: [section] headers, key=value lines,           */
/* case-insensitive names, values to end of line).                    */
/* ------------------------------------------------------------------ */
inline bool CNC_Ini_ProfileFind(char const *buffer, char const *section, char const *key,
                                char const **value_out, int *value_len_out,
                                char const **line_value_start)
{
	char const *p = buffer;
	bool in_section = false;
	while (p && *p) {
		char const *line_end = p;
		char const *q;
		while (*line_end && *line_end != '\n') line_end++;
		q = p;
		while (q < line_end && (*q == ' ' || *q == '\t')) q++;
		if (q < line_end && *q == '[') {
			char const *close = q + 1;
			while (close < line_end && *close != ']') close++;
			{
				int len = (int)(close - (q + 1));
				char name[64];
				int i;
				if (len > 63) len = 63;
				for (i = 0; i < len; i++) name[i] = q[1 + i];
				name[len] = '\0';
				in_section = (_stricmp(name, section) == 0);
			}
		} else if (in_section && q < line_end) {
			char const *eq = q;
			while (eq < line_end && *eq != '=') eq++;
			if (eq < line_end) {
				int klen = (int)(eq - q);
				char kname[64];
				int i;
				while (klen > 0 && (q[klen - 1] == ' ' || q[klen - 1] == '\t')) klen--;
				if (klen > 63) klen = 63;
				for (i = 0; i < klen; i++) kname[i] = q[i];
				kname[klen] = '\0';
				if (_stricmp(kname, key) == 0) {
					char const *v = eq + 1;
					int vlen;
					while (v < line_end && (*v == ' ' || *v == '\t')) v++;
					vlen = (int)(line_end - v);
					while (vlen > 0 && v[vlen - 1] == '\r') vlen--;
					if (value_out) *value_out = v;
					if (value_len_out) *value_len_out = vlen;
					if (line_value_start) *line_value_start = v;
					return (true);
				}
			}
		}
		p = (*line_end == '\n') ? line_end + 1 : line_end;
	}
	return (false);
}

inline unsigned WWGetPrivateProfileString(char const *section, char const *key, char const *def,
                                          char *output, unsigned size, char const *buffer)
{
	char const *value = NULL;
	int vlen = 0;
	unsigned n = 0;
	if (size == 0) return (0);
	if (CNC_Ini_ProfileFind(buffer, section, key, &value, &vlen, NULL)) {
		while (n < size - 1 && (int)n < vlen) {
			output[n] = value[n];
			n++;
		}
	} else if (def) {
		while (n < size - 1 && def[n]) {
			output[n] = def[n];
			n++;
		}
	}
	output[n] = '\0';
	return (n);
}

inline int WWGetPrivateProfileInt(char const *section, char const *key, int def, char const *buffer)
{
	char const *value = NULL;
	int vlen = 0;
	char tmp[64];
	int i;
	if (!CNC_Ini_ProfileFind(buffer, section, key, &value, &vlen, NULL)) {
		return (def);
	}
	if (vlen > 63) vlen = 63;
	for (i = 0; i < vlen; i++) tmp[i] = value[i];
	tmp[vlen] = '\0';
	return (atoi(tmp));
}

inline int WWWritePrivateProfileString(char const *section, char const *key, char const *value, char *buffer)
{
	char const *vstart = NULL;
	int vlen = 0;
	char *base = buffer;
	if (CNC_Ini_ProfileFind(buffer, section, key, NULL, &vlen, &vstart)) {
		int newlen = (int)strlen(value);
		char *vend = (char *)vstart + vlen;
		memmove(vend + newlen, vend, strlen(vend) + 1);
		memcpy((char *)vstart, value, (size_t)newlen);
		return (1);
	}
	{
		char *end = base + strlen(base);
		char line[512];
		if (CNC_Ini_ProfileFind(buffer, section, "\x01\x02none", NULL, NULL, NULL)) {
			/* unreachable marker */
		}
		/* Append the key line; add the section header when the section
		** header is absent (best-effort placement at buffer end). */
		{
			bool have_section = false;
			char const *p = buffer;
			while (*p) {
				char const *le = p;
				while (*le && *le != '\n') le++;
				if (*p == '[') {
					char name[64];
					int len = 0;
					char const *q = p + 1;
					while (q < le && *q != ']' && len < 63) name[len++] = *q++;
					name[len] = '\0';
					if (_stricmp(name, section) == 0) have_section = true;
				}
				p = (*le == '\n') ? le + 1 : le;
			}
			if (!have_section) {
				sprintf(line, "[%s]\r\n", section);
				strcpy(end, line);
				end += strlen(line);
			}
		}
		sprintf(line, "%s=%s\r\n", key, value);
		strcpy(end, line);
	}
	return (1);
}

inline int WWWritePrivateProfileInt(char const *section, char const *key, int value, char *buffer)
{
	char tmp[32];
	sprintf(tmp, "%d", value);
	return (WWWritePrivateProfileString(section, key, tmp, buffer));
}

/* ------------------------------------------------------------------ */
/* File registry + CCFileClass.                                       */
/* ------------------------------------------------------------------ */
struct CNCIniFileEntry {
	char Name[64];
	char Content[16384];
	int Length;
	bool Available;
};
extern CNCIniFileEntry CNC_Ini_Files[16];
extern int CNC_Ini_FilesCount;

inline CNCIniFileEntry *CNC_Ini_FindFile(char const *name, bool create)
{
	int i;
	for (i = 0; i < CNC_Ini_FilesCount; i++) {
		if (strcmp(CNC_Ini_Files[i].Name, name) == 0) return (&CNC_Ini_Files[i]);
	}
	if (create && CNC_Ini_FilesCount < 16) {
		CNCIniFileEntry *e = &CNC_Ini_Files[CNC_Ini_FilesCount++];
		memset(e, 0, sizeof(*e));
		strncpy(e->Name, name, sizeof(e->Name) - 1);
		e->Available = true;
		return (e);
	}
	return (NULL);
}

class CCFileClass
{
	public:
		char CNC_Name[64];
		CCFileClass(void) { CNC_Name[0] = '\0'; }
		CCFileClass(char const *name) { Set_Name(name); }
		void Set_Name(char const *name)
		{
			strncpy(CNC_Name, name ? name : "", sizeof(CNC_Name) - 1);
			CNC_Name[sizeof(CNC_Name) - 1] = '\0';
		}
		bool Is_Available(void) const
		{
			CNCIniFileEntry *e = CNC_Ini_FindFile(CNC_Name, false);
			return (e && e->Available);
		}
		unsigned Read(void *buffer, unsigned size)
		{
			CNCIniFileEntry *e = CNC_Ini_FindFile(CNC_Name, false);
			unsigned n = 0;
			if (e && e->Available) {
				unsigned avail = (unsigned)e->Length;
				n = size < avail ? size : avail;
				memcpy(buffer, e->Content, n);
			}
			return (n);
		}
		unsigned Write(void *buffer, unsigned size)
		{
			CNCIniFileEntry *e = CNC_Ini_FindFile(CNC_Name, true);
			unsigned n = size;
			if (!e) return (0);
			if (n > sizeof(e->Content)) n = (unsigned)sizeof(e->Content);
			memcpy(e->Content, buffer, n);
			e->Length = (int)n;
			e->Available = true;
			return (n);
		}
};

/* ------------------------------------------------------------------ */
/* Object model surface (de-virtualised; see the header note).        */
/* ------------------------------------------------------------------ */
extern int CNC_Ini_CreatedUnitTypes[512];
extern int CNC_Ini_CreatedUnitHouses[512];
extern int CNC_Ini_CreatedUnitCount;
extern int CNC_Ini_CreatedInfantryTypes[512];
extern int CNC_Ini_CreatedInfantryHouses[512];
extern int CNC_Ini_CreatedInfantryCount;

class ObjectClass
{
	public:
		RTTIType CNC_WhatAmI;
		int CNC_UnlimboCalls;
		COORDINATE CNC_LastUnlimboCoord;
		DirType CNC_LastUnlimboDir;
		ObjectClass(void)
			: CNC_WhatAmI(RTTI_NONE), CNC_UnlimboCalls(0),
			  CNC_LastUnlimboCoord(0), CNC_LastUnlimboDir(DIR_N) {}
		RTTIType What_Am_I(void) const { return (CNC_WhatAmI); }
		bool Unlimbo(COORDINATE coord, DirType dir)
		{
			CNC_UnlimboCalls++;
			CNC_LastUnlimboCoord = coord;
			CNC_LastUnlimboDir = dir;
			return (CNC_Ini_UnlimboResult);
		}
};

class TechnoClass : public ObjectClass
{
	public:
		MissionType CNC_Mission;
		int CNC_SetMissionCalls;
		TechnoClass(void) : CNC_Mission(MISSION_NONE), CNC_SetMissionCalls(0) {}
		void Set_Mission(MissionType mission)
		{
			CNC_Mission = mission;
			CNC_SetMissionCalls++;
		}
};

class UnitClass : public TechnoClass
{
	public:
		UnitType CNC_Type;
		HousesType CNC_House;
		UnitClass(void) : CNC_Type(UNIT_NONE), CNC_House(HOUSE_NONE)
		{
			CNC_WhatAmI = RTTI_UNIT;
		}
		UnitClass(UnitType type, HousesType house) : CNC_Type(type), CNC_House(house)
		{
			CNC_WhatAmI = RTTI_UNIT;
			CNC_Ini_ObjectsCreated++;
			if (CNC_Ini_CreatedUnitCount < 512) {
				CNC_Ini_CreatedUnitTypes[CNC_Ini_CreatedUnitCount] = (int)type;
				CNC_Ini_CreatedUnitHouses[CNC_Ini_CreatedUnitCount] = (int)house;
				CNC_Ini_CreatedUnitCount++;
			}
		}
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_UNIT);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_UNIT);
		}
};

class InfantryClass : public TechnoClass
{
	public:
		InfantryType CNC_Type;
		HousesType CNC_House;
		InfantryClass(void) : CNC_Type(INFANTRY_NONE), CNC_House(HOUSE_NONE)
		{
			CNC_WhatAmI = RTTI_INFANTRY;
		}
		InfantryClass(InfantryType type, HousesType house) : CNC_Type(type), CNC_House(house)
		{
			CNC_WhatAmI = RTTI_INFANTRY;
			CNC_Ini_ObjectsCreated++;
			if (CNC_Ini_CreatedInfantryCount < 512) {
				CNC_Ini_CreatedInfantryTypes[CNC_Ini_CreatedInfantryCount] = (int)type;
				CNC_Ini_CreatedInfantryHouses[CNC_Ini_CreatedInfantryCount] = (int)house;
				CNC_Ini_CreatedInfantryCount++;
			}
		}
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_INFANTRY);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_INFANTRY);
		}
};

class HouseTypeClass
{
	public:
		char Prefix;
		char IniName[32];
		HouseTypeClass(void) : Prefix('\0') { IniName[0] = '\0'; }
		static HouseTypeClass &As_Reference(HousesType house);
		static HousesType From_Name(char const *name);
};

class HouseClass
{
	public:
		char Name[MPLAYER_NAME_MAX];
		bool IsHuman;
		int Credits;
		int InitialCredits;
		HousesType ActLike;
		int BlitzTime;
		int FlagHome;
		int FlagLocation;
		int StartLocationOverride;
		int MaxUnit;
		HouseTypeClass *Class;
		int CNC_InitCalls;
		int CNC_InitColor;
		int CNC_InitPref;
		int CNC_InitCredits;
		int CNC_HandicapCalls;
		int CNC_LastHandicap;
		int CNC_ClobberCalls;
		unsigned int CNC_AllyMask;
		int CNC_FlagAttachCalls;
		void *CNC_FlagAttachPtr;
		bool CNC_FlagAttachFlag;
		HouseClass(void)
			: IsHuman(false), Credits(0), InitialCredits(0), ActLike(HOUSE_NONE),
			  BlitzTime(0), FlagHome(0), FlagLocation(0), StartLocationOverride(0), MaxUnit(0),
			  Class(NULL), CNC_InitCalls(0), CNC_InitColor(0), CNC_InitPref(0),
			  CNC_InitCredits(0), CNC_HandicapCalls(0), CNC_LastHandicap(0),
			  CNC_ClobberCalls(0), CNC_AllyMask(0), CNC_FlagAttachCalls(0),
			  CNC_FlagAttachPtr(NULL), CNC_FlagAttachFlag(false)
		{
			Name[0] = '\0';
		}
		static HouseClass *As_Pointer(HousesType house);
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_HOUSE);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_HOUSE);
		}
		void Assign_Handicap(DiffType diff)
		{
			CNC_HandicapCalls++;
			CNC_LastHandicap = (int)diff;
		}
		void Init_Data(PlayerColorType color, HousesType pref, int credits)
		{
			CNC_InitCalls++;
			CNC_InitColor = (int)color;
			CNC_InitPref = (int)pref;
			CNC_InitCredits = credits;
		}
		void Clobber_All(void) { CNC_ClobberCalls++; }
		void Make_Ally(HousesType house)
		{
			if ((int)house >= 0 && (int)house < 31) {
				CNC_AllyMask |= (1u << (unsigned int)house);
			}
		}
		void Flag_Attach(UnitClass *unit, bool attach)
		{
			CNC_FlagAttachCalls++;
			CNC_FlagAttachPtr = (void *)unit;
			CNC_FlagAttachFlag = attach;
		}
};

class TriggerClass
{
	public:
		enum { ACTION_BEGIN_PRODUCTION = 1 };
		enum { PERSISTANT = 1 };
		char Name[32];
		EventType Event;
		int Action;
		HousesType House;
		int IsPersistant;
		int AttachCount;
		TriggerClass(void)
			: Event(EVENT_NONE), Action(0), House(HOUSE_NONE), IsPersistant(0), AttachCount(0)
		{
			Name[0] = '\0';
			CNC_Ini_TriggerCreated++;
		}
		void Set_Name(char const *name)
		{
			strncpy(Name, name ? name : "", sizeof(Name) - 1);
			Name[sizeof(Name) - 1] = '\0';
		}
		static TriggerClass *As_Pointer(char const *name);
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_TRIGGER);
		}
		static void Write_INI(char *buffer, bool /*unused*/)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_TRIGGER);
		}
};

struct CNCIniTriggerEntry {
	char Name[32];
	TriggerClass *Ptr;
};
extern CNCIniTriggerEntry CNC_Ini_Triggers[16];
extern int CNC_Ini_TriggersCount;

inline TriggerClass *TriggerClass::As_Pointer(char const *name)
{
	int i;
	for (i = 0; i < CNC_Ini_TriggersCount; i++) {
		if (strcmp(CNC_Ini_Triggers[i].Name, name ? name : "") == 0) {
			return (CNC_Ini_Triggers[i].Ptr);
		}
	}
	return (NULL);
}

class BuildingClass : public TechnoClass
{
	public:
		HousesType CNC_Owner;
		StructType CNC_Type;
		TriggerClass *Trigger;
		BuildingClass(void) : CNC_Owner(HOUSE_NONE), CNC_Type(STRUCT_NONE), Trigger(NULL) {}
		HousesType Owner(void) const { return (CNC_Owner); }
		bool operator == (StructType type) const { return (CNC_Type == type); }
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_BUILDING);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_BUILDING);
		}
};

/* The Read_INI/Write_INI-only classes the unit drives. */
class TeamTypeClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_TEAMTYPE);
		}
		static void Write_INI(char *buffer, bool /*unused*/)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_TEAMTYPE);
		}
};
class TemplateClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_TEMPLATE);
		}
};
class TerrainClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_TERRAIN);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_TERRAIN);
		}
};
class AircraftClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_AIRCRAFT);
		}
};
class OverlayClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_OVERLAY);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_OVERLAY);
		}
};
class SmudgeClass
{
	public:
		static void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_SMUDGE);
		}
		static void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_SMUDGE);
		}
};

class CellClass
{
	public:
		TechnoClass *CNC_Techno;
		int CNC_LandOverride;
		int CNC_OverrideCalls;
		CellClass(void) : CNC_Techno(NULL), CNC_LandOverride(-1), CNC_OverrideCalls(0) {}
		TechnoClass *Cell_Techno(void) const { return (CNC_Techno); }
		void Override_Land_Type(LandType land)
		{
			CNC_LandOverride = (int)land;
			CNC_OverrideCalls++;
		}
};

class MapClass
{
	public:
		CellClass Array[MAP_CELL_TOTAL];
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		MapClass(void) : MapCellX(0), MapCellY(0), MapCellWidth(MAP_CELL_W), MapCellHeight(MAP_CELL_H) {}
		CellClass &operator [](CELL cell)
		{
			return (Array[(unsigned int)cell & (MAP_CELL_TOTAL - 1)]);
		}
		CellClass const &operator [](CELL cell) const
		{
			return (Array[(unsigned int)cell & (MAP_CELL_TOTAL - 1)]);
		}
		void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_MAP);
		}
		void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_MAP);
		}
		bool Read_Binary(char *root, cnc_ulong *crc)
		{
			(void)root;
			(void)crc;
			CNC_Ini_MapReadBinaryCalls++;
			return (CNC_Ini_MapReadBinaryResult);
		}
		bool Read_Binary_File(char *name, cnc_ulong *crc)
		{
			(void)name;
			(void)crc;
			CNC_Ini_MapReadBinaryFileCalls++;
			return (CNC_Ini_MapReadBinaryFileResult);
		}
		void Write_Binary(char *root)
		{
			(void)root;
			CNC_Ini_MapWriteBinaryCalls++;
		}
		void Overpass(void) { CNC_Ini_MapOverpassCalls++; }
		void Place_Random_Crate(void) { CNC_Ini_MapPlaceCrateCalls++; }
		bool In_Radar(CELL cell) const
		{
			(void)cell;
			return (CNC_Ini_InRadarResult);
		}
};

class BaseClass
{
	public:
		void Read_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordRead(CNC_INI_READ_BASE);
		}
		void Write_INI(char *buffer)
		{
			(void)buffer;
			CNC_Ini_RecordWrite(CNC_INI_WRITE_BASE);
		}
};

class ThemeControlClass
{
	public:
		ThemeType From_Name(char const *name)
		{
			CNC_Ini_ThemeFromNameCalls++;
			strncpy(CNC_Ini_ThemeFromNameLast, name ? name : "", sizeof(CNC_Ini_ThemeFromNameLast) - 1);
			CNC_Ini_ThemeFromNameLast[sizeof(CNC_Ini_ThemeFromNameLast) - 1] = '\0';
			return (CNC_Ini_ThemeFromName);
		}
		char const *Base_Name(ThemeType theme)
		{
			(void)theme;
			return (CNC_Ini_ThemeBaseName);
		}
};

class SpecialClass
{
	public:
		bool IsJurassic;
		bool IsEasy;
		bool IsDifficult;
		bool IsCaptureTheFlag;
		SpecialClass(void) : IsJurassic(false), IsEasy(false), IsDifficult(false), IsCaptureTheFlag(false) {}
};

/* Harness-filled recorder heaps (see the header note). */
struct CNCIniBuildingHeap {
	BuildingClass *Array[64];
	int CNC_Count;
	int CNC_Length;
	CNCIniBuildingHeap(void) : CNC_Count(0), CNC_Length(0) {}
	int Count(void) const { return (CNC_Count); }
	int Length(void) const { return (CNC_Length); }
	BuildingClass *Ptr(int index) const { return (Array[index]); }
};
struct CNCIniUnitHeap {
	UnitClass *Array[512];
	int CNC_Count;
	int CNC_Length;
	CNCIniUnitHeap(void) : CNC_Count(0), CNC_Length(0) {}
	int Count(void) const { return (CNC_Count); }
	int Length(void) const { return (CNC_Length); }
	UnitClass *Ptr(int index) const { return (Array[index]); }
};
struct CNCIniInfantryHeap {
	InfantryClass *Array[512];
	int CNC_Count;
	int CNC_Length;
	CNCIniInfantryHeap(void) : CNC_Count(0), CNC_Length(0) {}
	int Count(void) const { return (CNC_Count); }
	int Length(void) const { return (CNC_Length); }
	InfantryClass *Ptr(int index) const { return (Array[index]); }
};

/* Game globals (EXTERNS.H spellings and widths). */
extern char *_ShapeBuffer;
extern cnc_ulong _ShapeBufferSize;
extern int ScenarioInit;
extern unsigned Scenario;
extern cnc_ulong ScenarioCRC;
extern int RequiredCD;
extern GameType GameToPlay;
extern ScenarioPlayerType ScenPlayer;
extern unsigned BuildLevel;
extern char ScenarioName[_MAX_FNAME + _MAX_EXT];
extern char BriefingText[512];
extern char IntroMovie[_MAX_FNAME + _MAX_EXT];
extern char BriefMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie2[_MAX_FNAME + _MAX_EXT];
extern char WinMovie3[_MAX_FNAME + _MAX_EXT];
extern char WinMovie4[_MAX_FNAME + _MAX_EXT];
extern char LoseMovie[_MAX_FNAME + _MAX_EXT];
extern char ActionMovie[_MAX_FNAME + _MAX_EXT];
extern char MovieThemeName[_MAX_FNAME + _MAX_EXT];
extern HouseClass *PlayerPtr;
extern HousesType Whom;
extern int CarryOverMoney;
extern int CarryOverCap;
extern int CarryOverPercent;
extern ThemeType TransitTheme;
extern bool AreThingiesEnabled;
extern bool RunningAsDLL;
extern bool Debug_Map;
extern int MPlayerCount;
extern int MPlayerMax;
extern unsigned char MPlayerLocalID;
extern int MPlayerBases;
extern int MPlayerCredits;
extern int MPlayerGoodies;
extern int MPlayerGhosts;
extern int MPlayerUnitCount;
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern int MPlayerBlitz;
extern CELL Waypoint[WAYPT_COUNT];
extern TriggerClass *CellTriggers[MAP_CELL_TOTAL];
extern MapClass Map;
extern BaseClass Base;
extern ThemeControlClass Theme;
extern SpecialClass Special;
extern CNCIniBuildingHeap Buildings;
extern CNCIniUnitHeap Units;
extern CNCIniInfantryHeap Infantry;
extern HouseClass CNC_Ini_Houses[HOUSE_COUNT];
extern HouseTypeClass CNC_Ini_HouseTypes[HOUSE_COUNT];

inline HouseClass *HouseClass::As_Pointer(HousesType house)
{
	if ((int)house < 0 || (int)house >= (int)HOUSE_COUNT) return (NULL);
	return (&CNC_Ini_Houses[(int)house]);
}
inline HouseTypeClass &HouseTypeClass::As_Reference(HousesType house)
{
	int idx = (int)house;
	if (idx < 0 || idx >= (int)HOUSE_COUNT) idx = 0;
	return (CNC_Ini_HouseTypes[idx]);
}
inline HousesType HouseTypeClass::From_Name(char const *name)
{
	CNC_Ini_HouseFromNameCalls++;
	strncpy(CNC_Ini_HouseFromNameLast, name ? name : "", sizeof(CNC_Ini_HouseFromNameLast) - 1);
	CNC_Ini_HouseFromNameLast[sizeof(CNC_Ini_HouseFromNameLast) - 1] = '\0';
	return (CNC_Ini_HouseFromNameResult);
}

#endif
