// mpgsetstub.cpp -- recorder definitions for REDALERT/MPGSET.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mpgsetstub.h"
#include <cstdio>
#include <cstring>

static MpgsetStubRecord record;
static KeyboardClass KeyboardInstance;
static char SeenBuffStorage[8];

PaletteClass CCPalette;
GraphicBufferClass VisiblePage;
void *SeenBuff = SeenBuffStorage;
KeyboardClass *Keyboard = &KeyboardInstance;
ThemeClass Theme;
AllSurfacesClass AllSurfaces;

static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

FileClass::FileClass(char const *filename)
{
	FileName[0] = '\0';
	if (filename) std::snprintf(FileName, sizeof(FileName), "%s", filename);
}

RawFileClass::RawFileClass(char const *filename) : FileClass(filename)
{
	record.RawFileCtorCalls++;
	std::snprintf(record.LastRawFileName, sizeof(record.LastRawFileName), "%s", FileName);
}

bool INIClass::Load(FileClass &file)
{
	(void)file;
	return record.IniLoadResult != 0;
}

void INIClass::Get_String(char const *section, char const *key, char const *def,
	char *buffer, unsigned int size)
{
	record.IniGetStringCalls++;
	std::snprintf(record.LastGetSection, sizeof(record.LastGetSection), "%s", section ? section : "");
	std::snprintf(record.LastGetKey, sizeof(record.LastGetKey), "%s", key ? key : "");
	if (buffer && size > 0) {
		const char *src = record.IniDeviceValue[0] ? record.IniDeviceValue : (def ? def : "");
		std::snprintf(buffer, size, "%s", src);
	}
}

void INIClass::Put_String(char const *section, char const *key, char const *value)
{
	record.IniPutStringCalls++;
	std::snprintf(record.LastPutSection, sizeof(record.LastPutSection), "%s", section ? section : "");
	std::snprintf(record.LastPutKey, sizeof(record.LastPutKey), "%s", key ? key : "");
	std::snprintf(record.LastPutValue, sizeof(record.LastPutValue), "%s", value ? value : "");
}

void INIClass::Save(FileClass &file)
{
	(void)file;
	record.IniSaveCalls++;
}

KeyNumType GadgetClass::Input(void)
{
	record.InputCalls++;
	if (record.InputPos < record.InputSeqLen)
		return record.InputSeq[record.InputPos++];
	return KN_ESC;
}

void GadgetClass::Add_Tail(GadgetClass &gadget)
{
	(void)gadget;
	record.AddTailCalls++;
}

TextButtonClass::TextButtonClass(int id, int text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(text), TextHash(0), X(x), Y(y), W(w), H(h)
{
	(void)flags;
	record.TextButtonCtorCalls++;
}

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(-1), TextHash(hash_cstr(text)), X(x), Y(y), W(w), H(h)
{
	(void)flags;
	record.TextButtonCtorCalls++;
}

ListClass::ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: ButtonId(id), SelectedIndex(0), ItemCount(0)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)up; (void)down;
	LastItem[0] = '\0';
	record.ListCtorCalls++;
}

void ListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	ItemCount++;
	std::snprintf(LastItem, sizeof(LastItem), "%s", item ? item : "");
	std::snprintf(record.LastItem, sizeof(record.LastItem), "%s", item ? item : "");
}

void const *MFCD::Retrieve(char const *filename)
{
	record.MFCDCalls++;
	std::snprintf(record.LastMFCDName, sizeof(record.LastMFCDName), "%s", filename ? filename : "");
	return SeenBuffStorage;
}

void PaletteClass::Set(void) { record.PaletteSetCalls++; }
void GraphicBufferClass::Clear(void) { record.VisibleClearCalls++; }
void KeyboardClass::Clear(void) { record.KeyboardClearCalls++; }
void ThemeClass::Fade_Out(void) { record.ThemeFadeCalls++; }
void ThemeClass::Queue_Song(int theme)
{
	record.QueueSongCalls++;
	record.LastSong = theme;
}

void *Set_Logic_Page(void *page)
{
	(void)page;
	record.SetLogicPageCalls++;
	return SeenBuff;
}

void Fancy_Text_Print(int text, int x, int y, int fore, int back, int flags)
{
	record.FancyCalls++;
	record.LastFancyText = text;
	record.LastFancyX = x;
	record.LastFancyY = y;
	record.LastFancyFore = fore;
	record.LastFancyBack = back;
	record.LastFancyFlags = flags;
}

void Dialog_Box(int x, int y, int w, int h)
{
	record.DialogBoxCalls++;
	record.LastBoxX = x; record.LastBoxY = y; record.LastBoxW = w; record.LastBoxH = h;
}

void Draw_Caption(char const *text, int x, int y, int w)
{
	(void)x; (void)y; (void)w;
	record.DrawCaptionCalls++;
	std::snprintf(record.LastCaption, sizeof(record.LastCaption), "%s", text ? text : "");
}

void Load_Title_Page(bool forced)
{
	(void)forced;
	record.LoadTitleCalls++;
}

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }

extern "C" {
MpgsetStubRecord *CNC_MPGSET_Record_Get(void) { return &record; }
void CNC_MPGSET_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(&AllSurfaces, 0, sizeof(AllSurfaces));
}
void CNC_MPGSET_IniLoad_Set(int result) { record.IniLoadResult = result; }
void CNC_MPGSET_IniDevice_Set(char const *value)
{
	record.IniDeviceValue[0] = '\0';
	if (value) std::snprintf(record.IniDeviceValue, sizeof(record.IniDeviceValue), "%s", value);
}
void CNC_MPGSET_Input_Set(int index, int keynum)
{
	if (index >= 0 && index < 16) {
		record.InputSeq[index] = keynum;
		if (index + 1 > record.InputSeqLen) record.InputSeqLen = index + 1;
	}
}
void CNC_MPGSET_Input_Clear(void)
{
	record.InputSeqLen = 0;
	record.InputPos = 0;
}
void CNC_MPGSET_Surfaces_Set(int value) { AllSurfaces.SurfacesRestored = value != 0; }
} /* extern "C" */
