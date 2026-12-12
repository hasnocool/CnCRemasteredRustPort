#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `REDALERT/EXPAND.CPP` needs from the object model -- the Red
// Alert copy.
//
// `REDALERT/EXPAND.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped`:
// 201 own live lines, and the `*Class` set is `CCFileClass`, `EListClass`,
// `EObjectClass`, `GadgetClass`, `ListClass` and `TextButtonClass`.
//
// The unit is `Expansion_CS_Present` (the `EXPAND.MIX`/Counterstrike probe),
// the local `EObjectClass`/`EListClass` pair, and `Expansion_Dialog` -- the
// gadget construction and layout arithmetic, the `SCxxEA.INI` scan into the
// list, the redraw pass, the input switch and the item teardown. The
// `FIXIT_CSII`, `FIXIT_VERSION_3` and `GERMAN`/`FRENCH` branches are compiled
// out under the shipped defines (`RedAlert.vcxproj:71` carries `WIN32`,
// `ENGLISH`, `NDEBUG` and nothing else relevant), so the extraction carries the
// live `WIN32` body only.
//
// The base is de-virtualised here, the way `expand_td` does for its list:
//
//   * `GadgetClass`: the constructor, `Draw_All` (`GADGET.CPP:448-455`), the
//     draw gate `Draw_Me` (`:423-431`), the scripted `Input`, and the reached
//     `LinkClass` list operations (`Add` `LINK.CPP:269-306`, `Get_Next`).
//   * `ControlClass` (`CONTROL.CPP:71-76`), `ToggleClass` (`TOGGLE.CPP:62-68`)
//     and `TextButtonClass`'s int-text constructor (`TEXTBTN.CPP:140-158`) with
//     the `-1` measurement.
//   * `ListClass`: the constructor's reached initialisation (`LIST.CPP:79-110`,
//     with the scroll-gadget geometry omitted -- the closure never crosses
//     `LineCount`), `Draw_Me` (`LIST.CPP:356-395`), `Add_Item(char const *)`
//     (`LIST.CPP:173-196`), `Get_Item` (`LIST.CPP:464-472`) and `Current_Item`
//     (`LIST.CPP:488-495`).
//   * `ScenarioClass`: the shipped `Set_Scenario_Name(char const *)`
//     (`SCENARIO.CPP:1990-2018`) and the two fields the dialog reads/writes
//     (`SCENARIO.H:103,113`).
//   * `DynamicVectorClass<char const *>` (`VECTOR.H`), narrowed to `Add`,
//     `Count` and `operator[]`; the storage is bounded at 128 entries.
//
// The window, display, file and INI layers are seams shared with
// `expandstub.cpp` (C++) and `rust/cnc_expand` (Rust), so the differential
// harness can drive both without a screen, a font, a MIX archive or a disk.
//
// Shipped values pinned here, from the **Red Alert** headers:
// `TXT_OK` 37, `TXT_CANCEL` 27, `TXT_NEW_MISSIONS` 362, `TXT_ALLIES` 473,
// `TXT_SOVIET` 474 and `TXT_NONE` 0 (`CONQUER.H`); `TPF_6PT_GRAD` 0x0006,
// `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100, `TPF_MEDIUM_COLOR` 0x1000,
// `TPF_BRIGHT_COLOR` 0x2000 and `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:2860-2875`);
// `KN_RETURN` 0x0D, `KN_ESC` 0x1B, `KN_BUTTON` 0x8000 and `BUTTON_FLAG` 0x8000
// (`KEYBOARD.H:617,557,643`, `MAPEDIT.H:163`); `LEFTPRESS` 1,
// `LEFTRELEASE` 4, `RIGHTPRESS` 0x10 and `KEYBOARD` 0x100 (`GADGET.H:101-110`);
// `TBLACK` 0 (`WIN32LIB/wwstd.h:319-339`); the scenario enums
// (`DEFINES.H:1259-1306`) and the house enum (`DEFINES.H:1171-1195`).
#ifndef EXPANDSTUB_H
#define EXPANDSTUB_H

/* The shipped build define (`RedAlert.vcxproj:71` carries `WIN32`), pinned
** here so the C++ half takes the live `WIN32` body in `expand.cpp` (560x300
** at (40, 50)) regardless of the harness compile line, matching the Rust
** side. Without it the pre-WIN32 DOS branch (236x162) is compiled instead. */
#ifndef WIN32
#define WIN32 1
#endif

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0

/* `DEFINES.H:1894-1915`'s `TextPrintType` (`unsigned short`). */
typedef unsigned short TextPrintType;

/* `DEFINES.H:2860-2875`, the bits this unit tests or sets. */
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_NOSHADOW = 0x0010,
	TPF_CENTER = 0x0100,
	TPF_MEDIUM_COLOR = 0x1000,
	TPF_BRIGHT_COLOR = 0x2000,
	TPF_USE_GRAD_PAL = 0x4000
};

/* `DEFINES.H:2893`: `TPF_BUTTON` is `TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW`. */
#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)

/* `WIN32LIB/wwstd.h:319-339`'s `ColorType`, the values this unit passes. */
#define TBLACK 0

/* `CONQUER.H`, the text ids this unit uses. */
#define TXT_NONE                 0
#define TXT_CANCEL               27
#define TXT_OK                   37
#define TXT_NEW_MISSIONS         362
#define TXT_ALLIES               473
#define TXT_SOVIET               474

/* `GADGET.H:99-110`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `COMPAT.H:41`'s `KeyNumType` is an `int` (`KEYBOARD.H:617,557,643`). */
typedef int KeyNumType;
#define KN_NONE   0
#define KN_RETURN 0x0D
#define KN_ESC    0x1B
#define KN_BUTTON 0x8000

/* `MAPEDIT.H:163`. */
#define BUTTON_FLAG 0x8000

/* `DEFINES.H:1259-1306`, the scenario enums. */
typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_SPAIN,
	SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR,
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

/* `DEFINES.H:1171-1195`. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

/* `DEFINES.H:2651-2658`, the Red Alert box styles. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `DEFINES.H:3498-3512`; the print seam takes the scheme pointer. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

/* The sentinel the scripted key source consumes to simulate a DirectDraw
** surface restore between two input passes; the source sets
** `AllSurfaces.SurfacesRestored` and returns `KN_NONE` to the dialog. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

/* The differential event kinds. The layouts are repeated verbatim in
** `expandstub.cpp` and `rust/cnc_expand/src/lib.rs`. */
enum CNC_Expand_EventKind {
	CNC_EV_FILE_QUERY = 1,
	CNC_EV_FILE_READ = 2,
	CNC_EV_GADGET = 3,
	CNC_EV_LINK = 4,
	CNC_EV_ITEM = 5,
	CNC_EV_DRAW_ALL = 6,
	CNC_EV_VISIT = 7,
	CNC_EV_PRINT = 8,
	CNC_EV_FILL = 9,
	CNC_EV_WINDOW = 10,
	CNC_EV_INPUT = 11,
	CNC_EV_TEXT_STRING = 12,
	CNC_EV_CS_PRESENT = 13,
	CNC_EV_SCENARIO = 14,
	CNC_EV_ITEM_NAME = 15
};

/* One recorded closure call. `Text` carries up to 192 literal bytes, so the
** list-item payload -- a four-byte scenario number followed by the label -- is
** compared exactly, not by a digest. */
struct CNC_Expand_Event {
	int Kind;
	int A;
	int B;
	int C;
	int D;
	int E;
	int F;
	int G;
	int H;
	int TextLength;
	char Text[192];
};

struct CNC_Expand_Record {
	int Count;
	CNC_Expand_Event Event[1024];
};

/* The one recorder seam the translated closure calls. */
void CNC_Expand_Push(int kind, int a, int b, int c, int d, int e, int f,
	int g, int h, void const *data, int length);

/* The scripted inputs. `expandstub.cpp` (C++) and the crate (Rust) implement
** them; the harness sets the same scripts on both sides. */
int CNC_File_Is_Available(char const *name);
cnc_long CNC_File_Read(char const *name, void *buffer, cnc_long size);
KeyNumType CNC_Next_Input(void);
int CNC_Expand_LineHeight(void);
int CNC_Expand_Font_Height(void);
int CNC_Expand_Font_Spacing(void);
int CNC_CS_Installed(void);
char const *Text_String(int text);
int String_Pixel_Width(char const *text);
int Char_Pixel_Width(char c);

/* The record accessor, shared by the harness and the crate's C ABI. */
extern "C" const CNC_Expand_Record *CNC_Expand_Record_Get(void);
extern "C" void CNC_Expand_Record_Reset(void);

/* The script setters the C++ half of the harness drives. */
void CNC_File_Clear(void);
void CNC_File_Add(char const *name);
void CNC_File_Set_Text(char const *text);
void CNC_Input_Clear(void);
void CNC_Input_Add(int key);
void CNC_Line_Height_Set(int height);
void CNC_Font_Metrics_Set(int height, int spacing);
void CNC_Seen_Width_Set(int width);
void CNC_Surfaces_Restored_Set(int value);
void CNC_CS_Installed_Set(int value);
extern "C" void CNC_Expand_Reset(void);

/* The display surface globals the module reads and the game globals the
** dialog's accept/cancel branches write. */
class GraphicViewPortClass;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass *LogicPage;
extern char *_ShapeBuffer;
extern RemapControlType CNC_ColorScheme;

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};
extern SurfaceMonitorClass AllSurfaces;

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the two calls the
** list makes. Bodies are recorders in `expandstub.cpp`. */
class GraphicViewPortClass {
	public:
		int Width;
		int Height;

		int Get_Width(void) { return Width; }
		int Get_Height(void) { return Height; }
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/GBUFFER.H:212-213`, a recorder for the logic-page switch. */
void Set_Logic_Page(GraphicViewPortClass &ptr);

/* `WIN32LIB/PALETTE.H`'s `PaletteClass`, narrowed to the fade call. */
class PaletteClass {
	public:
		void Set(int time = 0, void (*callback)(void) = 0) const;
};
extern PaletteClass CCPalette;

/* The window layer (`FUNCTION.H:669`, `EXTERNS.H:317`), all recorders. */
void Load_Title_Page(bool visible = false);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Call_Back(void);
void Hide_Mouse(void);
void Show_Mouse(void);
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, bool decorative);

/* `FUNCTION.H:510`. */
bool Is_Counterstrike_Installed(void);

/* `FUNCTION.H:597`; the scheme pointer is the print seam, not this unit's
** arithmetic. */
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, int width = -1,
	int const *tabs = 0);

/* `FUNCTION.H:608`; the shipped scanner lives in `PROFILE.CPP`. This is the
** `[section] entry` read for the one shape this unit makes. */
inline char * WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *retbuffer, int retlen, char *profile)
{
	if (retbuffer) {
		if (def) {
			strncpy(retbuffer, def, retlen);
		}
		retbuffer[retlen-1] = '\0';
	}
	if (!profile || !section || !entry) {
		return(retbuffer);
	}

	char *ptr = profile;
	while (*ptr) {
		if (*ptr == '[') {
			char *name = ptr + 1;
			char *close = name;
			while (*close && *close != ']') close++;
			int match = (*close == ']');
			if (match) {
				int i = 0;
				while (section[i]) {
					char a = name[i];
					char b = section[i];
					if (a >= 'A' && a <= 'Z') a = (char)(a + ('a' - 'A'));
					if (b >= 'A' && b <= 'Z') b = (char)(b + ('a' - 'A'));
					if (a != b) { match = 0; break; }
					i++;
				}
				if (match && (name + i) != close) {
					match = 0;
				}
			}
			if (match) {
				char *line = close + 1;
				while (*line && *line != '\n') line++;
				if (*line == '\n') line++;
				while (*line && *line != '[') {
					char *value = line;
					int i = 0;
					int same = 1;
					while (entry[i]) {
						char a = line[i];
						char b = entry[i];
						if (a >= 'A' && a <= 'Z') a = (char)(a + ('a' - 'A'));
						if (b >= 'A' && b <= 'Z') b = (char)(b + ('a' - 'A'));
						if (a != b) { same = 0; break; }
						i++;
					}
					if (same && line[i] == '=') {
						value = line + i + 1;
						int out = 0;
						while (*value && *value != '\r' && *value != '\n') {
							if (out < retlen-1) {
								retbuffer[out++] = *value;
							}
							value++;
						}
						retbuffer[out] = '\0';
						return(retbuffer);
					}
					while (*line && *line != '\n') line++;
					if (*line == '\n') line++;
				}
				break;
			}
		}
		while (*ptr && *ptr != '\n') ptr++;
		if (*ptr == '\n') ptr++;
	}
	return(NULL);
}

/* `CCFILE.H:49-67`, with the file layer scripted. */
class CCFileClass {
	public:
		CCFileClass(void) { Name[0] = '\0'; }
		CCFileClass(char const *filename) { Set_Name(filename); }

		void Set_Name(char const *filename)
		{
			strncpy(Name, filename ? filename : "", sizeof(Name)-1);
			Name[sizeof(Name)-1] = '\0';
		}

		int Is_Available(int forced=false)
		{
			(void)forced;
			return(CNC_File_Is_Available(Name));
		}

		cnc_long Read(void *buffer, cnc_long size)
		{
			return(CNC_File_Read(Name, buffer, size));
		}

		char Name[64];
};

/* `EXTERNS.H:62`'s `MixFileClass<CCFileClass>` shape lookup, narrowed to the
** static `Retrieve`. */
class MFCD {
	public:
		static void const *Retrieve(char const *name);
};

/* `SCENARIO.H:46,103,113`, narrowed to the one method and two fields the
** dialog touches. */
class ScenarioClass {
	public:
		ScenarioClass(void) { Scenario = 0; ScenarioName[0] = '\0'; }
		void Set_Scenario_Name(char const *name);

		int Scenario;
		char ScenarioName[256];
};
extern ScenarioClass Scen;

/* `EXTERNS.H`'s selected house. */
extern HousesType Whom;

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to the reached surface. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; }

		int Add(T const & object)
		{
			if (ActiveCount >= 128) return(false);
			Items[ActiveCount++] = object;
			return(true);
		}

		int Count(void) const { return(ActiveCount); }

		T & operator[](unsigned index) { return(Items[index]); }
		T const & operator[](unsigned index) const { return(Items[index]); }

	private:
		T Items[128];
		int ActiveCount;
};


/* `GADGET.H`/`LINK.H`'s gadget list, the reached `LinkClass` surface
** flattened in. */
class GadgetClass {
	public:
		GadgetClass(void);

		GadgetClass & Add(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }
		GadgetClass * Head_Of_List(void);

		void Draw_All(bool forced=true);
		virtual int Draw_Me(int forced=false);
		virtual KeyNumType Input(void);
		void Flag_To_Redraw(void) { IsToRepaint = true; }

		static RemapControlType *Get_Color_Scheme(void)
			{ return(&CNC_ColorScheme); }

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		GadgetClass *Next;
		GadgetClass *Prev;

		/* Observability: the de-virtualised dispatch label. Not shipped state. */
		unsigned CNC_Kind;
};

inline GadgetClass::GadgetClass(void)
{
	X = 0;
	Y = 0;
	Width = 0;
	Height = 0;
	Flags = 0;
	IsToRepaint = false;
	IsSticky = false;
	IsDisabled = false;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
}

/* `GADGET.CPP:109-116` through `LINK.CPP:269-306`, body verbatim. */
inline GadgetClass & GadgetClass::Add(GadgetClass & object)
{
	GadgetClass *ptr;

	ptr = object.Next;

	object.Next = this;
	Prev = &object;

	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}

	CNC_Expand_Push(CNC_EV_LINK, (int)CNC_Kind, (int)object.CNC_Kind, X, Y,
		Width, Height, 0, 0, NULL, 0);

	return(*Head_Of_List());
}

/* `LINK.CPP`'s `Head_Of_List`. */
inline GadgetClass * GadgetClass::Head_Of_List(void)
{
	GadgetClass *link = this;
	while (link->Prev) {
		link = link->Prev;
	}
	return(link);
}

/* `GADGET.CPP:448-455`, body verbatim. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Expand_Push(CNC_EV_DRAW_ALL, forced ? 1 : 0, 0, 0, 0, 0, 0, 0, 0,
		NULL, 0);

	GadgetClass *gadget = this;

	while (gadget != NULL) {
		int redrew = gadget->Draw_Me(forced);
		CNC_Expand_Push(CNC_EV_VISIT, (int)gadget->X, (int)gadget->Y,
			(int)gadget->Width, (int)gadget->Height, redrew,
			(int)gadget->IsToRepaint, 0, 0, NULL, 0);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:423-431`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* The scripted key source standing in for the shipped `Input` loop. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Expand_Push(CNC_EV_INPUT, (int)key, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
	return(key);
}

/* `CONTROL.H:55`'s `ControlClass` with the reached `GadgetClass` fields
** already flattened above. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;
};

/* `CONTROL.CPP:71-76`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;
	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}
	ID = id;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 1;
}

/* `TOGGLE.H`'s `ToggleClass`. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-68`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

/* `TEXTBTN.H`'s `TextButtonClass`, the reached int-text surface. */
class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);

		char const *String;
		TextPrintType PrintFlags;
		unsigned IsBlackBorder;
		int TextID;
};

/* `TEXTBTN.CPP:140-158`, with the measurement inputs supplied by the closure. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	String(0),
	IsBlackBorder(blackborder)
{
	PrintFlags = style;
	Set_Text(text);

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = CNC_Expand_Font_Height()+CNC_Expand_Font_Spacing()+2;
		}
	}

	CNC_Kind = 3;
	CNC_Expand_Push(CNC_EV_GADGET, 3, (int)ID, X, Y, Width, Height, text, 0,
		NULL, 0);
}

/* `TEXTBTN.CPP:254-259`. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != TXT_NONE) {
		TextID = text;
		String = Text_String(text);
		Flag_To_Redraw();
		if (resize && String) {
			Width = String_Pixel_Width(String)+8;
			Height = CNC_Expand_Font_Height()+CNC_Expand_Font_Spacing()+2;
		}
	}
}

/* `LIST.H:56`'s `ListClass`, flattened onto the reached `ControlClass`. */
class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const *up, void const *down);

		virtual int Add_Item(char const *text);
		virtual int Add_Item(int text);
		int Count(void) { return List.Count(); }
		char const *Current_Item(void) const;
		char const *Get_Item(int index) const;
		virtual int Draw_Me(int forced);
		virtual void Draw_Entry(int index, int x, int y, int width,
			int selected);

		TextPrintType TextFlags;
		int const *Tabs;
		DynamicVectorClass<char const *> List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `LIST.CPP:79-110`, with the font-derived `LineHeight` taken from the
** closure input and the never-crossed scroll-gadget construction omitted. */
inline ListClass::ListClass(int id, int x, int y, int w, int h,
	TextPrintType flags, void const *up, void const *down) :
	ControlClass(id, x, y, w, h, LEFTPRESS | LEFTRELEASE | KEYBOARD, false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	IsScrollActive = false;
	Tabs = 0;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	LineHeight = CNC_Expand_LineHeight();
	LineCount = (h-1) / LineHeight;
	CNC_Kind = 4;

	CNC_Expand_Push(CNC_EV_GADGET, 4, (int)ID, X, Y, Width, Height,
		LineHeight, LineCount, NULL, 0);
}

/* `LIST.CPP:173-196`, with the scroll-bar branch left out because the
** closure never adds more entries than `LineCount`. */
inline int ListClass::Add_Item(char const *text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();
	}
	return(List.Count() - 1);
}

/* `LIST.CPP`'s number-text overload. */
inline int ListClass::Add_Item(int text)
{
	if (text != TXT_NONE) {
		Add_Item(Text_String(text));
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:464-472`, body verbatim. */
inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) return (NULL);

	index = (index < List.Count()-1) ? index : List.Count()-1;
	return(List[index]);
}

/* `LIST.CPP:488-495`. */
inline char const * ListClass::Current_Item(void) const
{
	if (List.Count() <= SelectedIndex) {
		return(0);
	}
	return(List[SelectedIndex]);
}

/* `LIST.CPP:356-395`, body verbatim over the flattened base. */
inline int ListClass::Draw_Me(int forced)
{
	if (GadgetClass::Draw_Me(forced)) {

		if (LogicPage == &SeenBuff) {
			Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);
		}

		Draw_Box(X, Y, Width, Height, BOXSTYLE_BOX, true);

		if (List.Count()) {
			for (int index = 0; index < LineCount; index++)  {
				int line = CurrentTopIndex + index;

				if (List.Count() > line) {
					Draw_Entry(line, X+1, Y+(LineHeight*index)+1, Width-2,
						(line == SelectedIndex));
				}
			}
		}

		if (LogicPage == &SeenBuff) {
			Conditional_Show_Mouse();
		}
		return(true);
	}
	return(false);
}

/* `LIST.CPP:681-697`, the base entry renderer; the unit's `EListClass`
** override is the one this closure instantiates. */
inline void ListClass::Draw_Entry(int index, int x, int y, int width,
	int selected)
{
	if (TextFlags & TPF_6PT_GRAD) {
		TextPrintType flags = TextFlags;

		if (selected) {
			flags = flags | TPF_BRIGHT_COLOR;
			LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, 1);
		} else {
			if (!(flags & TPF_USE_GRAD_PAL)) {
				flags = flags | TPF_MEDIUM_COLOR;
			}
		}

		Conquer_Clip_Text_Print(List[index], x, y, &CNC_ColorScheme, TBLACK,
			flags, width, Tabs);

	} else {
		Conquer_Clip_Text_Print(List[index], x, y, &CNC_ColorScheme, TBLACK,
			TextFlags, width, Tabs);
	}
}

#endif
