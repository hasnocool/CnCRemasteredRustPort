#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/INICODE.CPP (cnc_inicode): the reached
// slice of the INI/scenario machinery -- WWGetPrivateProfileString/
// Int over an in-memory INI text, CCFileClass over a scripted file
// image, the BigInt/SHAEngine digest plumbing, Write_Bin_* staging
// into a malloc'd buffer, and the Read_INI recorder fan-out. The
// unit body sits under #ifdef TOFIX, which no shipped build defines
// (measured 0 own live lines with --defines shipped); this stub
// defines it (the cnc_mcimovie precedent) so the shipped body
// translates. KEY_D/KEY_N are defined nowhere in the shipped tree
// (dead-code constants); the stub supplies scripted values.
// inicodestub.cpp is translated with the unit; lib.rs mirrors the
// record accessors.
#ifndef INICODESTUB_H
#define INICODESTUB_H

#define TOFIX 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef MIN
#define MIN(a, b) ((a) < (b) ? (a) : (b))
#endif

#define _MAX_FNAME 80
#define _MAX_EXT 4
#define MEM_NORMAL 0
#define WRITE 1
#include <stdio.h>
#include <assert.h>

#define HOUSE_GREECE 1
#define HOUSE_MULTI1 12
#define THEME_NONE (-1)
#define GAME_NORMAL 0
#define TXT_SCENARIO_ERROR 9001
#define TXT_OK 9002
#define KEY_D "65537"
#define KEY_N "100000007"

extern char _staging_buffer[32000];
extern cnc_ulong ScenarioCRC;

// Stub BigInt: a four-limb little-endian value; only Limb[0] takes
// part in the stub arithmetic (DERDecode reads a count-prefixed
// byte string, Decode_ASCII parses a decimal u64, exp_b_mod_c is
// u64 powmod). The shipped Int<MAX_UNIT_PRECISION> is far wider;
// the digest copies the first 20 object bytes, which are Limb[0..2]
// here (Limb[1..] stay zero).
class BigInt {
	public:
		unsigned long long Limb[4];
		BigInt(void) { Limb[0] = Limb[1] = Limb[2] = Limb[3] = 0; }
		BigInt(int v) { Limb[0] = (unsigned long long)v; Limb[1] = Limb[2] = Limb[3] = 0; }
		void DERDecode(unsigned char *data);
		BigInt Decode_ASCII(char const *text);
		BigInt exp_b_mod_c(BigInt const &exp, BigInt const &mod);
};

// Stub SHAEngine: djb2 over the hashed bytes; Result emits 20
// deterministic bytes derived from the running hash.
class SHAEngine {
	public:
		SHAEngine(void) : HashValue(5381) {}
		void Hash(void const *data, cnc_long length);
		int Result(void *result) const;
		unsigned long long HashValue;
};

int WWGetPrivateProfileString(char const *section, char const *key, char const *def,
	char *buffer, unsigned int size, char const *ini);
int WWGetPrivateProfileInt(char const *section, char const *key, int def, char const *ini);

class WWMessageBoxClass {
	public:
		void Process(int message, int button);
};
WWMessageBoxClass &WWMessageBox(void);

class CCFileClass {
	public:
		CCFileClass(char const *filename);
		cnc_long Read(void *buffer, cnc_long size);
		void Set_Name(char const *filename);
		void Cache(int size);
		void Open(int mode);
		cnc_long Write(void const *buffer, cnc_long size);
		void Close(void);
		char FileName[256];
};

void Add_CRC(cnc_ulong *crc, cnc_ulong value);
cnc_ulong Ini_Binary_Version(void);
void *Alloc(cnc_ulong size, int flags);
void Free(void *ptr);
void Print_Error_End_Exit(char const *message);

void Write_Bin_Init(char *buffer, cnc_ulong size);
void Write_Bin_String(char const *str, int len, char *buffer);
void Write_Bin_Num(void *ptr, int size, char *buffer);
int Write_Bin_Length(char *buffer);

class ScenarioClass {
	public:
		char IntroMovie[32];
		char BriefMovie[32];
		char WinMovie[32];
		char LoseMovie[32];
		char ActionMovie[32];
		char BriefingText[1024];
		int TransitTheme;
		int PlayerHouse;
		int CarryOverPercent;
		int CarryOverMoney;
		int CarryOverCap;
		int Percent;
		int IsToCarryOver;
		int IsToInherit;
		ScenarioClass(void) { memset(this, 0, sizeof(*this)); }
};
extern ScenarioClass Scen;

class ThemeClass {
	public:
		int From_Name(char const *name);
};
extern ThemeClass Theme;

class HouseTypeClass {
	public:
		static int From_Name(char const *name);
};

class SessionClass {
	public:
		int Type;
		SessionClass(void) : Type(0) {}
};
extern SessionClass Session;

class HouseClass {
	public:
		bool IsHuman;
		cnc_long Credits;
		struct { cnc_long InitialCredits; } Control;
		HouseClass(void) : IsHuman(false), Credits(0) { Control.InitialCredits = 0; }
		static void Read_INI(char *ini);
		static HouseClass *As_Pointer(int house);
};
extern HouseClass *PlayerPtr;

class TeamTypeClass { public: static void Read_INI(char *ini); };
class TriggerClass { public: static void Read_INI(char *ini); };
class TerrainClass { public: static void Read_INI(char *ini); };
class UnitClass { public: static void Read_INI(char *ini); };
class AircraftClass { public: static void Read_INI(char *ini); };
class VesselClass { public: static void Read_INI(char *ini); };
class InfantryClass { public: static void Read_INI(char *ini); };
class BuildingClass { public: static void Read_INI(char *ini); };
class OverlayClass { public: static void Read_INI(char *ini); };
class SmudgeClass { public: static void Read_INI(char *ini); };

class MapClass {
	public:
		void Read_INI(char *ini);
		bool Read_Binary(char *root, cnc_ulong *crc);
};
extern MapClass Map;

class BaseClass {
	public:
		void Read_INI(char *ini);
};
extern BaseClass Base;

void Call_Back(void);
void Assign_Houses(void);
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal);
unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed);

void Get_Scenario_Digest(char *digest, char *buffer);
bool Read_Scenario_INI_Write_INB(char *root, bool fresh);

struct InicodeStubRecord {
	int GetStringCalls;
	int GetIntCalls;
	int MessageBoxCalls;
	int LastMsg1;
	int LastMsg2;
	int ReadINICalls[13];
	int CallBackCalls;
	int AssignHousesCalls;
	int CRCCalls;
	int FileReadCalls;
	int FileWriteCalls;
	int FileOpenCalls;
	int FileCloseCalls;
	int FileCacheCalls;
	int SetNameCalls;
	char LastFileName[256];
	char FileContent[8192];
	int FileContentLen;
	unsigned char Written[8192];
	int WrittenLen;
	int BinLengthFail;
	int MapBinaryCalls;
	int MapBinaryResult;
	int AllocCalls;
	int ThemeValue;
	int ThemeCalls;
	long long LastThemeNameHash;
	int HouseValue;
	int HouseFromNameCalls;
	long long LastHouseNameHash;
	cnc_ulong IniVersion;
	int PlayerHouseIdx;
	int ErrorExitCalls;
	long long LastErrorHash;
};

#ifdef __cplusplus
extern "C" {
#endif
struct InicodeStubRecord *CNC_INICODE_Record_Get(void);
void CNC_INICODE_Record_Reset(void);
void CNC_INICODE_File_Set(char const *content);
void CNC_INICODE_IniVersion_Set(cnc_ulong value);
void CNC_INICODE_Theme_Set(int value);
void CNC_INICODE_House_Set(int value);
void CNC_INICODE_MapBinary_Set(int result);
void CNC_INICODE_BinLengthFail_Set(int value);
void CNC_INICODE_HouseCredits_Set(int index, cnc_long credits, cnc_long initial);
#ifdef __cplusplus
}
#endif

#endif
