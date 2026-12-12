#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The engine closure the options unit's differential harness drives -- the
// C++ half.
//
// `TIBERIANDAWN/OPTIONS.CPP` is the options store arithmetic. Everything it
// reaches that is not that arithmetic is here: the sound/palette calls, the
// `CCFileClass` staging file, the INI staging-buffer readers/writers, the
// `Obfuscate` pass-phrase hash and the `SpecialClass` bits. The same state is
// held in `rust/cnc_options_td`, so both implementations see the same
// scripted inputs.
#include "options.h"

#include <map>
#include <string>

struct CNC_Options_TD_Record {
	int ScoreVolCalls;
	int LastScoreVol;
	int SoundCalls;
	int LastSound;
	int PaletteSets;
	int FileReads;
	int FileWrites;
	int FileWriteLen;
	int IniReads;
	int IniWrites;
	int ObfuscateCalls;
	long long LastObfuscate;
};

static CNC_Options_TD_Record Record;

static std::map<std::string, long long> IniInts;
static std::map<std::string, std::string> IniStrings;
static std::map<std::string, long long> ObfuscateMap;

static bool FileAvailable;
static std::string FileName;
static std::string FileText;
static int ReadIndex;

char _ShapeBuffer[4096];
int _ShapeBufferSize = 4096;
unsigned char OriginalPalette[768];
unsigned char GamePalette[768];
int InMainLoop;
SpecialClass Special;
int MPlayerMax;
int SlowPalette;

// --- the sound/palette layer ---------------------------------------------

void Set_Score_Vol(int volume)
{
	Record.ScoreVolCalls++;
	Record.LastScoreVol = volume;
}

void Sound_Effect(int voc, void *)
{
	Record.SoundCalls++;
	Record.LastSound = voc;
}

void Set_Palette(void *)
{
	Record.PaletteSets++;
}

// --- `CCFILE.H` ----------------------------------------------------------

int CCFileClass::Is_Available(void)
{
	return(FileAvailable);
}

int CCFileClass::Read(void *buffer, int size)
{
	Record.FileReads++;
	ReadIndex = 0;
	int count = (int)FileText.size();
	if (count > size) count = size;
	if (buffer && count > 0) {
		for (int i = 0; i < count; ++i) {
			((char *)buffer)[i] = FileText[i];
		}
	}
	return(count);
}

int CCFileClass::Write(void *buffer, int size)
{
	Record.FileWrites++;
	Record.FileWriteLen = size;
	if (buffer && size > 0) {
		FileText.assign((char const *)buffer, (size_t)size);
	}
	return(size);
}

void CCFileClass::Close(void)
{
}

void CCFileClass::Set_Name(char const *name)
{
	Name = name;
	FileName = name ? name : "";
}

// --- the INI staging-buffer calls ---------------------------------------

int WWGetPrivateProfileInt(char const *section, char const *entry, int def,
	char const *)
{
	Record.IniReads++;
	std::string key = std::string(section) + "\x1f" + entry;
	std::map<std::string, long long>::iterator found = IniInts.find(key);
	if (found == IniInts.end()) return(def);
	return((int)found->second);
}

int WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *output, int size, char const *)
{
	Record.IniReads++;
	std::string key = std::string(section) + "\x1f" + entry;
	std::string value = def ? def : "";
	std::map<std::string, std::string>::iterator found = IniStrings.find(key);
	if (found != IniStrings.end()) value = found->second;
	int count = (int)value.size();
	if (count > size - 1) count = size - 1;
	if (output && count > 0) {
		for (int i = 0; i < count; ++i) output[i] = value[i];
	}
	if (output) output[count] = '\0';
	return(count);
}

void WWWritePrivateProfileInt(char const *section, char const *entry, int value,
	char *)
{
	Record.IniWrites++;
	std::string key = std::string(section) + "\x1f" + entry;
	IniInts[key] = value;
}

// --- `INIT.CPP:2896` ----------------------------------------------------

cnc_long Obfuscate(char const *string)
{
	Record.ObfuscateCalls++;
	std::string key = string ? string : "";
	std::map<std::string, long long>::iterator found = ObfuscateMap.find(key);
	cnc_long result = 0;
	if (found != ObfuscateMap.end()) result = (cnc_long)found->second;
	Record.LastObfuscate = result;
	return(result);
}

// --- the harness side ----------------------------------------------------

extern "C" const CNC_Options_TD_Record *CNC_Options_TD_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Options_TD_Reset(void)
{
	Record = CNC_Options_TD_Record();
	IniInts.clear();
	IniStrings.clear();
	ObfuscateMap.clear();
	FileAvailable = false;
	FileName = "";
	FileText = "";
	ReadIndex = 0;
	InMainLoop = 0;
	Special = SpecialClass();
	MPlayerMax = 0;
	SlowPalette = 0;
	for (int i = 0; i < 768; ++i) {
		OriginalPalette[i] = 0;
		GamePalette[i] = 0;
	}
	for (int i = 0; i < _ShapeBufferSize; ++i) {
		_ShapeBuffer[i] = 0;
	}
}

extern "C" void CNC_Options_TD_Set_File_Available(int on)
{
	FileAvailable = (on != 0);
}

extern "C" void CNC_Options_TD_Set_File_Text(char const *text)
{
	FileText = text ? text : "";
}

extern "C" void CNC_Options_TD_Set_Ini_Int(char const *section,
	char const *entry, long long value)
{
	IniInts[std::string(section) + "\x1f" + entry] = value;
}

extern "C" void CNC_Options_TD_Set_Ini_String(char const *section,
	char const *entry, char const *value)
{
	IniStrings[std::string(section) + "\x1f" + entry] = value ? value : "";
}

extern "C" void CNC_Options_TD_Set_Obfuscate(char const *text, long long value)
{
	ObfuscateMap[text ? text : ""] = value;
}

extern "C" long long CNC_Options_TD_Ini_Get(char const *section,
	char const *entry)
{
	std::string key = std::string(section) + "\x1f" + entry;
	std::map<std::string, long long>::iterator found = IniInts.find(key);
	if (found == IniInts.end()) return(-1);
	return(found->second);
}

extern "C" int CNC_Options_TD_Ini_Write_Count(void)
{
	return(Record.IniWrites);
}

extern "C" void CNC_Options_TD_Set_In_Main_Loop(int on)
{
	InMainLoop = on;
}

extern "C" int CNC_Options_TD_Special_Bit(int bit)
{
	switch (bit) {
	case 0: return(Special.IsNamed != 0);
	case 1: return(Special.IsThreePoint != 0);
	case 2: return(Special.IsSeparate != 0);
	case 3: return(Special.IsMCVDeploy != 0);
	case 4: return(Special.IsRoad != 0);
	case 5: return(Special.IsTreeTarget != 0);
	case 6: return(Special.IsDefenderAdvantage != 0);
	case 7: return(Special.IsVariation != 0);
	case 8: return(Special.IsSmartDefense != 0);
	case 9: return(Special.IsScatter != 0);
	case 10: return(Special.IsGross != 0);
	case 11: return(Special.IsJuvenile != 0);
	case 12: return(Special.IsScrollMod != 0);
	default: return(0);
	}
}

extern "C" int CNC_Options_TD_MPlayer_Max(void)
{
	return(MPlayerMax);
}

extern "C" int CNC_Options_TD_Slow_Palette(void)
{
	return(SlowPalette);
}
