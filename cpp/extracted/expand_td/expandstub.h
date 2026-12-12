#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `expand.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/EXPAND.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped`, the unit's umbrella-stripped count is 0 own live lines and the
// umbrella-on count is 265: the whole unit sits inside `#ifdef NEWMENU`, and
// `NEWMENU` is defined by `DEFINES.H:73` (unless `DEMO`), a header that only
// reaches the unit through the umbrella. The code is live in the shipped build,
// so the migration mandate applies; the 0 is the strip artefact, not a
// dead unit.
//
// The unit is three functions and one local class:
//
//   * `Expansion_Present` -- `CCFileClass("EXPAND.DAT").Is_Available()`;
//   * `EListClass` -- a `ListClass` whose `Draw_Entry` override prints the item
//     text at `List[index]+sizeof(int)` (the item's first four bytes are the
//     scenario number), with the gradient/selected colour rules;
//   * `Expansion_Dialog` and `Bonus_Dialog` -- the two scenario pickers: the
//     gadget construction and layout arithmetic, the scenario file scan into
//     the list, the redraw pass, the input switch, and the item teardown.
//
// The base is de-virtualised here, the way `colrliststub.h` and
// `chekliststub.h` do for their lists:
//
//   * `GadgetClass`: the constructor, `Draw_All` (`GADGET.CPP`), the draw gate
//     `Draw_Me`, the scripted `Input`, and the reached `LinkClass` list
//     operations (`Add` 280-302, `Add_Tail` 353-366, `Head_Of_List`,
//     `Tail_Of_List`) with their bodies transcribed.
//   * `ControlClass` (`CONTROL.CPP:70-75` + `GADGET.CPP:101-117`),
//     `ToggleClass` (`TOGGLE.CPP:62-67`) and `TextButtonClass`'s int-text
//     constructor (`TEXTBTN.CPP:140-158`) with the `-1` measurement.
//   * `ListClass`: the constructor's reached initialisation (`LIST.CPP:79-112`,
//     with the up/down/slider gadget geometry omitted and the font-derived
//     `LineHeight` taken as a closure input), `Draw_Me` (`LIST.CPP:309-345`),
//     `Add_Item(char const *)` (`LIST.CPP:139-163`), `Get_Item`
//     (`LIST.CPP:417-423`) and `Current_Item` (`LIST.CPP:440-443`).
//   * `DynamicVectorClass<char const *>` (`VECTOR.H`), narrowed to `Add`,
//     `Count` and both `operator[]` accessors. Capacity is not this unit's
//     arithmetic; the storage is bounded at 128 entries.
//
// The window, display, file and INI layers are not this unit's arithmetic.
// They are seams shared with `cpp/extracted/expand_td/expandstub.cpp` (C++)
// and `rust/cnc_expand_td` (Rust), so the differential harness can drive both
// without a screen, a font, a MIX archive or a disk:
//
//   * `CCFileClass::Is_Available`/`Read` answer from a scripted file table and
//     a scripted file body (the header keeps the shipped call shapes).
//   * `WWGetPrivateProfileString` is the shipped `[section] entry` read for the
//     one call shape this unit makes (`[Basic]`/`Name`); the full scanner lives
//     in the separately migrated `cnc_profile_td`.
//   * `Set_Scenario_Name` is `INI.CPP:81-178` transcribed, with the house
//     prefix taken from a closure input (the shipped prefixes are rules data,
//     `HDATA.CPP:237`) and `Random_Pick` deterministic (the unit only calls the
//     explicit east/A branches).
//   * `Conquer_Clip_Text_Print`, `LogicPage`'s `Fill_Rect`, `Draw_Box`,
//     `Dialog_Box`, `Draw_Caption`, the mouse calls, `Load_Title_Screen`,
//     `Blit_Hid_Page_To_Seen_Buff`, `Call_Back`, `Hires_Retrieve` and
//     `Text_String` are recorders.
//
// Shipped values pinned here, from the **Tiberian Dawn** headers:
// `TXT_OK` 37, `TXT_CANCEL` 27, `TXT_MISSION_DESCRIPTION` 217,
// `TXT_BONUS_MISSIONS` 749 and `TXT_BONUS_MISSION_1..5` 750..754
// (`CONQUER.H:43,53,233,765-770`); `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW`
// 0x0010, `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000 and
// `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901,1906,1912-1914`);
// `KN_RETURN` 0x100D, `KN_ESC` 0x101B, `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H:488,486,655,44`); `LEFTPRESS` 1, `LEFTRELEASE` 4 and
// `RIGHTPRESS` 0x10 (`GADGET.H:100,102,104`); the `ColorType` values
// (`WIN32LIB/WWSTD.H:203-218`): `TBLACK` 0, `GREEN` 3, `BLUE` 11 and `WHITE`
// 15; `CC_GREEN` 3 and `CC_GREEN_SHADOW` 140 (`DEFINES.H:2810,2813`);
// `BOXSTYLE_GREEN_BOX` 10 (`DEFINES.H:1758-1773`); and the scenario enums
// (`DEFINES.H:707-747`).
#ifndef EXPANDSTUB_H
#define EXPANDSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0

/* `DEFINES.H:1894-1915`'s `TextPrintType` (`unsigned short`). */
typedef unsigned short TextPrintType;

/* `DEFINES.H:1901,1906,1912-1914`, the bits this unit tests or sets. */
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_NOSHADOW = 0x0010,
	TPF_MEDIUM_COLOR = 0x1000,
	TPF_BRIGHT_COLOR = 0x2000,
	TPF_USE_GRAD_PAL = 0x4000
};

/* `WIN32LIB/WWSTD.H:203-218`'s `ColorType`, the values this unit passes. */
#define TBLACK 0
#define GREEN 3
#define BLUE 11
#define WHITE 15

/* `DEFINES.H:2810,2813`. */
#define CC_GREEN 3
#define CC_GREEN_SHADOW 140

/* `CONQUER.H:43,53,233,765-770`. */
#define TXT_CANCEL               27
#define TXT_OK                   37
#define TXT_MISSION_DESCRIPTION  217
#define TXT_BONUS_MISSIONS       749
#define TXT_BONUS_MISSION_1      750
#define TXT_BONUS_MISSION_2      751
#define TXT_BONUS_MISSION_3      752
#define TXT_BONUS_MISSION_4      753
#define TXT_BONUS_MISSION_5      754

/* `GADGET.H:99-108`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `COMPAT.H:41`'s `KeyNumType` is an `int`
** (`WIN32LIB/KEYBOARD.H:488,486,655,44`). */
typedef int KeyNumType;
#define KN_NONE   0
#define KN_RETURN 0x100D
#define KN_ESC    0x101B
#define KN_BUTTON 0x8000

/* `DEFINES.H:707-747`, the scenario enums. */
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

/* `DEFINES.H:749` leaves the postfix increment commented out, but `INI.CPP:135`
** increments a `ScenarioVarType`. `cpp/extracted/combat_td` supplies the same
** missing operator; it is `(int)value + 1` narrowed back to the enum. */
inline ScenarioVarType operator++(ScenarioVarType & value, int)
{
	ScenarioVarType old = value;
	value = (ScenarioVarType)((int)value + 1);
	return(old);
}

/* `DEFINES.H:653-669`. */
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

/* `DEFINES.H:1758-1773`, the Tiberian Dawn set. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_BLUE_UP = 2,
	BOXSTYLE_DIS_DOWN = 3,
	BOXSTYLE_DIS_RAISED = 4,
	BOXSTYLE_RAISED_ARROW = 5,
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7,
	BOXSTYLE_GREEN_DIS_DOWN = 8,
	BOXSTYLE_GREEN_DIS_RAISED = 9,
	BOXSTYLE_GREEN_BOX = 10,
	BOXSTYLE_GREEN_BORDER = 11,
	BOXSTYLE_COUNT = 12
};

/* The sentinel the scripted key source consumes to simulate a DirectDraw
** surface restore between two input passes; the source sets
** `AllSurfaces.SurfacesRestored` and returns `KN_NONE` to the dialog. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

/* The differential event kinds. The layouts are repeated verbatim in
** `expandstub.cpp` and `rust/cnc_expand_td/src/lib.rs`. */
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
	CNC_EV_TEXT_STRING = 12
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
char CNC_House_Prefix(int house);
int Random_Pick(int min, int max);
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
void CNC_House_Prefix_Set(int house, int value);
void CNC_Seen_Width_Set(int width);
void CNC_In_Main_Loop_Set(int value);
void CNC_Surfaces_Restored_Set(int value);
extern "C" void CNC_Expand_Reset(void);

/* The display surface globals the module reads (`EXTERNS.H:361,363,
** COMPAT.H:82, WIN32LIB/SHAPE.H:136, DRAWBUFF.H`) and the two game globals the
** dialog's accept/cancel branches write (`EXTERNS.H:187,201-203,393`). */
class GraphicViewPortClass;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern unsigned char *Palette;
extern GraphicViewPortClass *LogicPage;
extern char *_ShapeBuffer;
extern bool InMainLoop;
extern unsigned Scenario;
extern ScenarioPlayerType ScenPlayer;
extern ScenarioDirType ScenDir;
extern HousesType Whom;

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
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/GBUFFER.H:212-213`, a recorder for the logic-page switch. */
void Set_Logic_Page(GraphicViewPortClass &ptr);

/* The window layer (`EXTERNS.H:396`, `FUNCTION.H:443,489,780`,
** `WIN32LIB/MOUSE.H:114-115,45-46`), all recorders. */
void Load_Title_Screen(char const *name, GraphicViewPortClass *page,
	unsigned char *palette);
void Blit_Hid_Page_To_Seen_Buff(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Call_Back(void);
void Hide_Mouse(void);
void Show_Mouse(void);
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, bool decorative);

/* `FUNCTION.H:385`. */
void const *Hires_Retrieve(char const *name);

/* `FUNCTION.H:444`; the tabs argument is not observable here. */
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const *tabs);

/* `FUNCTION.H:608`; the shipped scanner lives in `PROFILE.CPP`, migrated
** separately as `cnc_profile_td`. This is the `[section] entry` read for the
** one shape this unit makes. */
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

/* The CRT's filename bounds `INI.CPP:87` uses. */
#define _MAX_FNAME 256
#define _MAX_EXT 32

/* `INI.CPP:81-178`, transcribed; the prefix is a closure input and the
** random branches are the unit's un-reached ones. */
inline void Set_Scenario_Name(char *buf, int scenario,
	ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	char c_player;
	char c_dir;
	char c_var;
	ScenarioVarType i;
	char fname[_MAX_FNAME+_MAX_EXT];

	switch (player) {
		case SCEN_PLAYER_GDI:
			c_player = CNC_House_Prefix(HOUSE_GOOD);
			break;
		case SCEN_PLAYER_NOD:
			c_player = CNC_House_Prefix(HOUSE_BAD);
			break;
		case SCEN_PLAYER_JP:
			c_player = CNC_House_Prefix(HOUSE_JP);
			break;
		default:
			c_player = CNC_House_Prefix(HOUSE_MULTI1);
			break;
	}

	switch (dir) {
		case SCEN_DIR_EAST:
			c_dir = 'E';
			break;
		case SCEN_DIR_WEST:
			c_dir = 'W';
			break;
		default:
		case SCEN_DIR_NONE:
			c_dir = (Random_Pick(0, 1) == 0) ? 'W' : 'E';
			break;
	}

	if (var == SCEN_VAR_NONE) {
		for (i = SCEN_VAR_FIRST; i < SCEN_VAR_COUNT; i++) {
			sprintf(fname, "SC%c%02d%c%c.INI", c_player, scenario, c_dir,
				'A' + i);
			if (!CCFileClass(fname).Is_Available()) {
				break;
			}
		}
		if (i==SCEN_VAR_FIRST) {
			c_var = 'X';
		} else {
			c_var = 'A' + Random_Pick(0, i-1);
		}
	} else {
		switch (var) {
			case SCEN_VAR_A: c_var = 'A'; break;
			case SCEN_VAR_B: c_var = 'B'; break;
			case SCEN_VAR_C: c_var = 'C'; break;
			case SCEN_VAR_D: c_var = 'D'; break;
			default: c_var = 'L'; break;
		}
	}

	sprintf(buf, "SC%c%02d%c%c", c_player, scenario, c_dir, c_var);
}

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
		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }
		GadgetClass * Head_Of_List(void);
		GadgetClass * Tail_Of_List(void);

		void Draw_All(bool forced=true);
		virtual int Draw_Me(int forced=false);
		virtual KeyNumType Input(void);
		void Flag_To_Redraw(void) { IsToRepaint = true; }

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

		/* Observability: the de-virtualised dispatch label. Not shipped state;
		** `descdlgstub.h` carries the same kind/id pair for its gadget list. */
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

/* `LINK.CPP:280-302`, body verbatim. */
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

	return(*Head_Of_List());
}

/* `LINK.CPP:353-366`, body verbatim (the tail helper returns a pointer here). */
inline GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	GadgetClass *ptr;

	ptr = object.Tail_Of_List();

	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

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

/* `LINK.CPP`'s `Tail_Of_List`. */
inline GadgetClass * GadgetClass::Tail_Of_List(void)
{
	GadgetClass *link = this;
	while (link->Next) {
		link = link->Next;
	}
	return(link);
}

/* `GADGET.CPP`'s `Draw_All`, body verbatim. */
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

/* `GADGET.CPP:383-391`, body verbatim. */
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

/* `CONTROL.CPP:70-75` + `GADGET.CPP:101-117`. */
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

/* `TOGGLE.CPP:62-67`. */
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

/* `TEXTBTN.CPP:223-233`, without the renderer. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != -1) {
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
		int Count(void) { return List.Count(); }
		char const *Current_Item(void);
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

/* `LIST.CPP:79-112`, with the font-derived `LineHeight` taken from the
** closure input and the never-observed scroll-gadget construction omitted. */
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

/* `LIST.CPP:139-163`, with the scroll-bar creation left out because
** `IsScrollActive` never becomes true in this closure. */
inline int ListClass::Add_Item(char const *text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();

		/* The payload is a four-byte scenario number followed by the label. */
		char const *label = text + sizeof(int);
		CNC_Expand_Push(CNC_EV_ITEM, List.Count()-1, (int)strlen(text), 0, 0,
			0, 0, 0, 0, text, (int)sizeof(int) + (int)strlen(label) + 1);
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:417-423`, body verbatim. */
inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) return (NULL);

	index = (index < List.Count()-1) ? index : List.Count()-1;
	return(List[index]);
}

/* `LIST.CPP:440-443`. */
inline char const * ListClass::Current_Item(void)
{
	return(List[SelectedIndex]);
}

/* `LIST.CPP:309-345`, body verbatim over the flattened base. */
inline int ListClass::Draw_Me(int forced)
{
	if (GadgetClass::Draw_Me(forced)) {

		if (LogicPage == &SeenBuff) {
			Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);
		}

		Draw_Box(X, Y, Width, Height, BOXSTYLE_GREEN_BOX, true);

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

/* `LIST.CPP:681-697`, the base entry renderer. The unit's `EListClass`
** override is the one this closure instantiates; the base body is kept so the
** shipped virtual declaration has its shipped definition. */
inline void ListClass::Draw_Entry(int index, int x, int y, int width,
	int selected)
{
	if (TextFlags & TPF_6PT_GRAD) {
		TextPrintType flags = TextFlags;

		if (selected) {
			flags = flags | TPF_BRIGHT_COLOR;
			LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, CC_GREEN_SHADOW);
		} else {
			if (!(flags & TPF_USE_GRAD_PAL)) {
				flags = flags | TPF_MEDIUM_COLOR;
			}
		}

		Conquer_Clip_Text_Print(List[index], x, y, CC_GREEN, TBLACK, flags, width, Tabs);

	} else {
		Conquer_Clip_Text_Print(List[index], x, y, (selected ? BLUE : WHITE), TBLACK, TextFlags, width, Tabs);
	}
}

#endif
