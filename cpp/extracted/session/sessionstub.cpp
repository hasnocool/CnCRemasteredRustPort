#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// sessionstub.cpp -- recorder definitions for REDALERT/SESSION.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "sessionstub.h"
#include <cstring>

static SessionStubRecord record;
static HouseClass HouseTable[16];
static AircraftClass AircraftTable[8];
static AnimClass AnimTable[8];
static BuildingClass BuildingTable[8];
static BulletClass BulletTable[8];
static InfantryClass InfantryTable[8];
static UnitClass UnitTable[8];
static RemapControlType SchemeInstance;
static GraphicPageClass LogicPageInstance;

HouseClass *PlayerPtr = 0;
SessionClass Session;
TrapTrackerClass<AircraftClass *> Aircraft;
TrapTrackerClass<AnimClass *> Anims;
TrapTrackerClass<BuildingClass *> Buildings;
TrapTrackerClass<BulletClass *> Bullets;
TrapTrackerClass<InfantryClass *> Infantry;
TrapTrackerClass<UnitClass *> Units;
RemapControlType ColorRemaps[16];
GraphicPageClass *LogicPage = &LogicPageInstance;

struct IniEntry {
	char File[64];
	char Section[32];
	char Key[64];
	char Value[128];
};
static IniEntry IniTable[64];
static int IniCount = 0;

struct FileEntry {
	char Name[64];
	int Available;
};
static FileEntry FileTable[16];
static int FileCount = 0;

struct FindEntry {
	char Pattern[32];
	char FileName[260];
	char AltName[260];
};
static FindEntry FindTable[32];
static int FindCount = 0;
static char CurFindPattern[32];
static int CurFindIndex = -1;

static void copy_str(char *dst, char const *src, int size)
{
	if (!src) src = "";
	strncpy(dst, src, size - 1);
	dst[size - 1] = 0;
}

RemapControlType *GadgetClass::Get_Color_Scheme(void)
{
	record.GetColorSchemeCalls++;
	return &SchemeInstance;
}

void GraphicPageClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	record.FillRectCalls++;
	record.LastFillX1 = x1;
	record.LastFillY1 = y1;
	record.LastFillX2 = x2;
	record.LastFillY2 = y2;
	record.LastFillColor = color;
}

void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, int width,
	int const *tabs)
{
	(void)tabs;
	record.ClipTextCalls++;
	record.LastClipX = (int)x;
	record.LastClipY = (int)y;
	record.LastClipBack = (int)back;
	record.LastClipFlags = (int)flag;
	record.LastClipWidth = width;
	record.LastClipSchemeShadow = fore ? fore->Shadow : -1;
	copy_str(record.LastClipText, text, sizeof(record.LastClipText));
}

int Pipe::Put(void const *data, int size)
{
	record.PipePutCalls++;
	if (data && size > 0) {
		int n = size;
		if (record.PipeLen + n > (int)sizeof(record.PipeData))
			n = (int)sizeof(record.PipeData) - record.PipeLen;
		if (n > 0) {
			memcpy(record.PipeData + record.PipeLen, data, n);
			record.PipeLen += n;
		}
	}
	return (size);
}

int Straw::Get(void *data, int size)
{
	record.StrawGetCalls++;
	if (data && size > 0) {
		int n = size;
		int avail = record.StrawLen - record.StrawPos;
		if (n > avail) n = avail;
		if (n > 0) {
			memcpy(data, record.StrawData + record.StrawPos, n);
			record.StrawPos += n;
			if (n < size) memset((char *)data + n, 0, size - n);
		} else {
			memset(data, 0, size);
		}
	}
	return (size);
}

void CCFileClass::Set_Name(char const *name)
{
	copy_str(Name, name, sizeof(Name));
	copy_str(record.LastCCFileName, Name, sizeof(record.LastCCFileName));
}

bool CCFileClass::Is_Available(void) const
{
	record.CCFileIsAvailableCalls++;
	for (int i = 0; i < FileCount; i++)
		if (strcmp(FileTable[i].Name, Name) == 0)
			return (FileTable[i].Available != 0);
	return (false);
}

int CCFileClass::Read(void *data, int size)
{
	record.FileReadCalls++;
	if (data && size > 0) {
		int n = size;
		int avail = record.FileReadLen - record.FileReadPos;
		if (n > avail) n = avail;
		if (n > 0) {
			memcpy(data, record.FileReadData + record.FileReadPos, n);
			record.FileReadPos += n;
			if (n < size) memset((char *)data + n, 0, size - n);
		} else {
			memset(data, 0, size);
		}
	}
	return (size);
}

int CCFileClass::Write(void const *data, int size)
{
	record.FileWriteCalls++;
	if (data && size > 0) {
		int n = size;
		if (record.FileWriteLen + n > (int)sizeof(record.FileWriteData))
			n = (int)sizeof(record.FileWriteData) - record.FileWriteLen;
		if (n > 0) {
			memcpy(record.FileWriteData + record.FileWriteLen, data, n);
			record.FileWriteLen += n;
		}
	}
	return (size);
}

bool INIClass::Load(CCFileClass &file)
{
	record.IniLoadCalls++;
	copy_str(FileName, file.Name, sizeof(FileName));
	copy_str(record.LastIniFile, file.Name, sizeof(record.LastIniFile));
	return (true);
}

static IniEntry const *ini_find(char const *file, char const *section,
	char const *key, int ordinal)
{
	int seen = 0;
	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniTable[i].File, file) != 0) continue;
		if (strcmp(IniTable[i].Section, section) != 0) continue;
		if (key) {
			if (strcmp(IniTable[i].Key, key) == 0) return &IniTable[i];
		} else {
			if (seen == ordinal) return &IniTable[i];
			seen++;
		}
	}
	return (0);
}

int INIClass::Entry_Count(char const *section) const
{
	int count = 0;
	for (int i = 0; i < IniCount; i++)
		if (strcmp(IniTable[i].File, FileName) == 0 &&
			strcmp(IniTable[i].Section, section) == 0)
			count++;
	return (count);
}

char const *INIClass::Get_Entry(char const *section, int index) const
{
	IniEntry const *e = ini_find(FileName, section, NULL, index);
	return (e ? e->Key : "");
}

void INIClass::Get_String(char const *section, char const *key,
	char const *def, char *buf, int size) const
{
	IniEntry const *e = ini_find(FileName, section, key, 0);
	char const *value = e ? e->Value : (def ? def : "");
	if (buf && size > 0) {
		strncpy(buf, value, size - 1);
		buf[size - 1] = 0;
	}
}

bool INIClass::Get_Bool(char const *section, char const *key, bool def) const
{
	IniEntry const *e = ini_find(FileName, section, key, 0);
	if (!e) return (def);
	return (strcmp(e->Value, "1") == 0 || strcmp(e->Value, "true") == 0 ||
		strcmp(e->Value, "TRUE") == 0);
}

HouseClass *HouseClass::As_Pointer(int house)
{
	record.HouseAsPointerCalls++;
	record.LastHouseArg = house;
	if (house < 0 || house >= 16) return (0);
	return &HouseTable[house];
}

bool Is_Counterstrike_Installed(void)
{
	record.CSInstalledCalls++;
	return (record.CounterstrikeInstalled != 0);
}

bool Is_Aftermath_Installed(void)
{
	record.AMInstalledCalls++;
	return (record.AftermathInstalled != 0);
}

static void fill_find_block(WIN32_FIND_DATA *block, FindEntry const *e)
{
	memset(block, 0, sizeof(*block));
	block->dwFileAttributes = 0;
	copy_str(block->cFileName, e->FileName, sizeof(block->cFileName));
	copy_str(block->cAlternateFileName, e->AltName,
		sizeof(block->cAlternateFileName));
}

HANDLE FindFirstFile(char const *pattern, WIN32_FIND_DATA *block)
{
	record.FindFirstCalls++;
	copy_str(record.LastFindPattern, pattern, sizeof(record.LastFindPattern));
	copy_str(CurFindPattern, pattern, sizeof(CurFindPattern));
	CurFindIndex = -1;
	for (int i = 0; i < FindCount; i++) {
		if (strcmp(FindTable[i].Pattern, pattern) == 0) {
			CurFindIndex = i;
			fill_find_block(block, &FindTable[i]);
			return ((HANDLE)(cnc_long)1);
		}
	}
	return (INVALID_HANDLE_VALUE);
}

int FindNextFile(HANDLE handle, WIN32_FIND_DATA *block)
{
	(void)handle;
	record.FindNextCalls++;
	if (CurFindIndex < 0) return (0);
	int next = CurFindIndex + 1;
	if (next < FindCount && strcmp(FindTable[next].Pattern, CurFindPattern) == 0) {
		CurFindIndex = next;
		fill_find_block(block, &FindTable[next]);
		return (1);
	}
	return (0);
}

extern "C" {
SessionStubRecord *CNC_SESSION_Record_Get(void) { return &record; }
void CNC_SESSION_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(IniTable, 0, sizeof(IniTable));
	IniCount = 0;
	memset(FileTable, 0, sizeof(FileTable));
	FileCount = 0;
	memset(FindTable, 0, sizeof(FindTable));
	FindCount = 0;
	CurFindIndex = -1;
	CurFindPattern[0] = 0;
	memset(HouseTable, 0, sizeof(HouseTable));
	for (int i = 0; i < 16; i++) HouseTable[i].IsHuman = false;
	memset(AircraftTable, 0, sizeof(AircraftTable));
	memset(AnimTable, 0, sizeof(AnimTable));
	memset(BuildingTable, 0, sizeof(BuildingTable));
	memset(BulletTable, 0, sizeof(BulletTable));
	memset(InfantryTable, 0, sizeof(InfantryTable));
	memset(UnitTable, 0, sizeof(UnitTable));
	for (int i = 0; i < 8; i++) {
		Aircraft.Items[i] = &AircraftTable[i];
		Anims.Items[i] = &AnimTable[i];
		Buildings.Items[i] = &BuildingTable[i];
		Bullets.Items[i] = &BulletTable[i];
		Infantry.Items[i] = &InfantryTable[i];
		Units.Items[i] = &UnitTable[i];
	}
	Aircraft.Count_ = 0;
	Anims.Count_ = 0;
	Buildings.Count_ = 0;
	Bullets.Count_ = 0;
	Infantry.Count_ = 0;
	Units.Count_ = 0;
	SchemeInstance.Shadow = 77;
	memset(ColorRemaps, 0, sizeof(ColorRemaps));
	ColorRemaps[PCOLOR_DIALOG_BLUE].Shadow = 101;
	ColorRemaps[PCOLOR_GREY].Shadow = 102;
	PlayerPtr = 0;
	memset(&Session, 0, sizeof(Session));
}
void CNC_SESSION_Ini_Set(char const *file, char const *section, char const *key, char const *value)
{
	if (IniCount >= 64) return;
	copy_str(IniTable[IniCount].File, file, sizeof(IniTable[IniCount].File));
	copy_str(IniTable[IniCount].Section, section, sizeof(IniTable[IniCount].Section));
	copy_str(IniTable[IniCount].Key, key, sizeof(IniTable[IniCount].Key));
	copy_str(IniTable[IniCount].Value, value, sizeof(IniTable[IniCount].Value));
	IniCount++;
}
void CNC_SESSION_File_Set(char const *name, int available)
{
	if (FileCount >= 16) return;
	copy_str(FileTable[FileCount].Name, name, sizeof(FileTable[FileCount].Name));
	FileTable[FileCount].Available = available;
	FileCount++;
}
void CNC_SESSION_Find_Add(char const *pattern, char const *filename, char const *altname)
{
	if (FindCount >= 32) return;
	copy_str(FindTable[FindCount].Pattern, pattern, sizeof(FindTable[FindCount].Pattern));
	copy_str(FindTable[FindCount].FileName, filename, sizeof(FindTable[FindCount].FileName));
	copy_str(FindTable[FindCount].AltName, altname, sizeof(FindTable[FindCount].AltName));
	FindCount++;
}
void CNC_SESSION_Straw_Set(char const *data, int len)
{
	memset(record.StrawData, 0, sizeof(record.StrawData));
	record.StrawLen = 0;
	record.StrawPos = 0;
	if (data && len > 0) {
		if (len > (int)sizeof(record.StrawData)) len = sizeof(record.StrawData);
		memcpy(record.StrawData, data, len);
		record.StrawLen = len;
	}
}
void CNC_SESSION_FileRead_Set(char const *data, int len)
{
	memset(record.FileReadData, 0, sizeof(record.FileReadData));
	record.FileReadLen = 0;
	record.FileReadPos = 0;
	if (data && len > 0) {
		if (len > (int)sizeof(record.FileReadData)) len = sizeof(record.FileReadData);
		memcpy(record.FileReadData, data, len);
		record.FileReadLen = len;
	}
}
void CNC_SESSION_Counterstrike_Set(int value) { record.CounterstrikeInstalled = value; }
void CNC_SESSION_Aftermath_Set(int value) { record.AftermathInstalled = value; }
void CNC_SESSION_House_Set(int idx, int is_human)
{
	if (idx >= 0 && idx < 16) HouseTable[idx].IsHuman = is_human != 0;
}
void CNC_SESSION_Player_Set(int idx)
{
	PlayerPtr = (idx >= 0 && idx < 16) ? &HouseTable[idx] : 0;
}
void CNC_SESSION_SessionMaxPlayers_Set(int value) { Session.MaxPlayers = value; }
void CNC_SESSION_TrapObject_Set(int tracker, int idx, long long coord, long long target)
{
	if (idx < 0 || idx >= 8) return;
	switch (tracker) {
	case 0: AircraftTable[idx].Coord = (COORDINATE)coord; AircraftTable[idx].TargetVal = (cnc_long)target; break;
	case 1: AnimTable[idx].Coord = (COORDINATE)coord; AnimTable[idx].TargetVal = (cnc_long)target; break;
	case 2: BuildingTable[idx].Coord = (COORDINATE)coord; BuildingTable[idx].TargetVal = (cnc_long)target; break;
	case 3: BulletTable[idx].Coord = (COORDINATE)coord; BulletTable[idx].TargetVal = (cnc_long)target; break;
	case 4: InfantryTable[idx].Coord = (COORDINATE)coord; InfantryTable[idx].TargetVal = (cnc_long)target; break;
	case 5: UnitTable[idx].Coord = (COORDINATE)coord; UnitTable[idx].TargetVal = (cnc_long)target; break;
	default: break;
	}
}
void CNC_SESSION_TrapCount_Set(int tracker, int count)
{
	switch (tracker) {
	case 0: Aircraft.Count_ = count; break;
	case 1: Anims.Count_ = count; break;
	case 2: Buildings.Count_ = count; break;
	case 3: Bullets.Count_ = count; break;
	case 4: Infantry.Count_ = count; break;
	case 5: Units.Count_ = count; break;
	default: break;
	}
}
} /* extern "C" */
