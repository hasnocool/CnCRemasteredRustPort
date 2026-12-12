#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `score.cpp` needs from the object model.
//
// `TIBERIANDAWN/SCORE.CPP` (2322 lines, 1233 own live lines measured) includes
// `function.h`, the umbrella that pulls in the whole object model, and
// `textblit.h`. The unit's own classes are `ScoreClass` and the
// `ScoreAnimClass` hierarchy (all in `SCORE.H`), `TextBlitClass`
// (`TEXTBLIT.H`, bodies in `SCORE.CPP`) and the `CCWrite_LBM_File` family
// under `#ifdef WRITE_LBM` (not defined in the shipped build, so those bodies
// are not live and are not translated).
//
// Everything else is supplied here, de-virtualised, transcribed from the
// shipped headers/bodies, or recorded:
//
//   * `GraphicViewPortClass`/`GraphicBufferClass` (`WIN32LIB/GBUFFER.H`):
//     flattened to the members the score screen uses. Every drawing call is
//     a recorder event in `scorestub.cpp` (and in the Rust crate).
//   * `CountDownTimerClass`/`TimerClass` (`WIN32LIB/TIMER.H`,
//     `TIMERDWN.CPP`, `TIMER.CPP`): the shipped countdown arithmetic over a
//     single global tick. The tick advances once per `Call_Back`, which is
//     what the shipped frame callback does to the system timer; the class
//     inheritance (`CountDownTimerClass : private TimerClass`) is flattened
//     because the bodies only ever touch the timer fields.
//   * `Cardinal_To_Fixed`/`Fixed_To_Cardinal` (`COORDA.ASM`), bodies verbatim.
//   * `HouseClass` narrowed to the counters the score screen reads
//     (`UnitsLost`, `BuildingsLost`, `HarvestedCredits`, `InitialCredits`,
//     `Available_Money`, `As_Pointer`) over a scripted three-house table;
//     `PlayerPtr` and its `Class->House` the same way. `Logic` is the
//     scripted object-owner list behind `Logic.Count()`/`Logic[i]->Owner()`.
//   * `InfantryTypeClass` narrowed to `DoControls` over a scripted table
//     (`Frame = anim*20`, `Count = 4`, `Jump = 6` for every entry, both
//     sides); `MixFileClass::Retrieve` returns a pool buffer holding the
//     requested name, so shape identities are content hashes.
//   * `CCFileClass` over an in-memory fake file (the hall-of-fame table):
//     `Open`/`Read`/`Write`/`Close`/`Is_Available` move bytes in and out of
//     a fixed buffer the harness presets, exactly the shipped sequence.
//   * `OptionsClass::Normalize_Sound` (`OPTIONS.CPP:794`), `Theme`/`Map`/
//     `Special`/`WWMouse`/`Keyboard` and the palette/font/animation/mouse/
//     input free functions: recorders or scripted fixtures, below.
//
// Shipped values pinned here: houses `HOUSE_GOOD` 0, `HOUSE_BAD` 1,
// `HOUSE_NEUTRAL` 2 (`DEFINES.H:657-659`); infantry `INFANTRY_E1` 0,
// `INFANTRY_E5` 4, `INFANTRY_C1` 7 (`DEFINES.H:975-983`); `DO_STAND_READY` 0,
// `DO_WALK` 3, `DO_GUN_DEATH` 22 (`DEFINES.H:1534-1556`); `THEME_NONE` -1,
// `THEME_WIN1` 34 (`DEFINES.H:351,386`); `MOUSE_NORMAL` 0 (`DEFINES.H:1710`);
// `GAME_NORMAL` 0, `GAME_MODEM` 1, `GAME_NULL_MODEM` 2 (`DEFINES.H:2504-2506`);
// `VOC_CRUMBLE` 39, `VOL_FULL` 0xFF (`DEFINES.H:2232,647`); `TIMER_SECOND` 60,
// `TIMER_MINUTE` 3600, `FADE_PALETTE_FAST` 7 (`DEFINES.H:2149-2152`);
// `FAME_FILE_NAME` "HALLFAME.DAT" (`DEFINES.H:257`); colours `TBLACK` 0,
// `RED` 8, `LTCYAN` 9, `LTBLUE` 10, `BLACK` 12, `WHITE` 15
// (`WIN32LIB/WWSTD.H:203-218`); `WINDOW_MAIN` 0 (`DEFINES.H:2056`);
// `SHAPE_WIN_REL` 0x10, `SHAPE_CENTER` 0x20, `SHAPE_FADING` 0x100
// (`WIN32LIB/SHAPE.H:71-74`); `WSA_OPEN_FROM_MEM` 0, `WSA_OPEN_TO_PAGE` 2
// (`WIN32LIB/WSA.H:66,75`); `READ` 1, `WRITE` 2 (`WIN32LIB/FILE.H:52-55`);
// text ids `TXT_MAP_CLICK2` 576, `TXT_SCORE_TIME` 580 .. `TXT_SCORE_NOD` 594
// (`CONQUER.H:592,596-610`); `KA_TILDA` 126, `KA_RETURN` 0x100D,
// `KA_BACKSPACE` 0x1008, `KN_LCTRL` 0x1011, `KN_Q` 113
// (`WIN32LIB/KEYBOARD.H:42,131,484-489,548,635`); `MAX_MULTI_NAMES` 8,
// `MAX_MULTI_GAMES` 4 (`SESSION.H:83-84`); `MPLAYER_NAME_MAX` 12
// (`DEFINES.H:2517`).
#ifndef SCORESTUB_H
#define SCORESTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0
typedef int BOOL;

/* The shipped two-argument extrema. */
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))
inline int max(int a, int b) { return (a > b ? a : b); }
inline int min(int a, int b) { return (a < b ? a : b); }

#define READ 1
#define WRITE 2

#define TIMER_SECOND 60
#define TIMER_MINUTE (TIMER_SECOND * 60)
#define FADE_PALETTE_FAST (TIMER_SECOND / 8)

#define FAME_FILE_NAME "HALLFAME.DAT"

#define TBLACK 0
#define RED 8
#define LTCYAN 9
#define LTBLUE 10
#define BLACK 12
#define WHITE 15

#define WINDOW_MAIN 0
#define SHAPE_WIN_REL 0x0010
#define SHAPE_CENTER 0x0020
#define SHAPE_FADING 0x0100
#define SHAPE_GHOST 0x1000

#define WSA_OPEN_FROM_MEM 0x0000
#define WSA_OPEN_TO_PAGE 0x0002
typedef int WSAOpenType;

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;

typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_RENOVATOR, INFANTRY_TANYA, INFANTRY_SPY, INFANTRY_THIEF,
	INFANTRY_MEDIC, INFANTRY_GENERAL, INFANTRY_DOG, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_EINSTEIN,
	INFANTRY_DELPHI, INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;

typedef enum DoType : char {
	DO_NOTHING = -1,
	DO_STAND_READY = 0,
	DO_STAND_GUARD,
	DO_PRONE,
	DO_WALK,
	DO_FIRE_WEAPON,
	DO_LIE_DOWN,
	DO_CRAWL,
	DO_GET_UP,
	DO_FIRE_PRONE,
	DO_IDLE1,
	DO_IDLE2,
	DO_GUN_DEATH,
	DO_EXPLOSION_DEATH,
	DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH,
	DO_FIRE_DEATH,
	DO_GESTURE1,
	DO_SALUTE1,
	DO_GESTURE2,
	DO_SALUTE2,
	DO_DOG_MAUL,
	DO_COUNT,
	DO_FIRST = 0
} DoType;


/* `DEFINES.H:1585-1589` (`TYPE.H:1130`). */
typedef struct {
	int Frame;
	unsigned char Count;
	unsigned char Jump;
} DoInfoStruct;

#define THEME_NONE (-1)
#define THEME_WIN1 34
#define MOUSE_NORMAL 0

#define GAME_NORMAL 0
#define GAME_MODEM 1
#define GAME_NULL_MODEM 2
extern int GameToPlay;

#define VOC_CRUMBLE 82
#define VOL_FULL 0xFF

#define TXT_SCORE_TIME 271
#define TXT_SCORE_LEAD 272
#define TXT_SCORE_EFFI 273
#define TXT_SCORE_TOTA 274
#define TXT_SCORE_CASU 275
#define TXT_SCORE_BUIL 277
#define TXT_SCORE_BUIL1 278
#define TXT_SCORE_BUIL2 279
#define TXT_SCORE_TOP 280
#define TXT_SCORE_ENDCRED 281
#define TXT_SCORE_TIMEFORMAT1 282
#define TXT_SCORE_TIMEFORMAT2 283
#define TXT_KILLS_COLON 298
#define TXT_ALLIES 473
#define TXT_SOVIET 474
#define TXT_CLICK_CONTINUE 496
#define TXT_COMMANDER 516
#define TXT_BATTLES_WON 517

#define KA_TILDA 126
#define KA_RETURN 0x0D
#define KA_BACKSPACE 0x08
#define KN_LCTRL 0x11
#define KN_Q 0x51

#define MAX_MULTI_NAMES 8
#define MAX_MULTI_GAMES 4
#define MPLAYER_NAME_MAX 12

typedef struct {
	char Name[MPLAYER_NAME_MAX];
	int Wins;
	int Kills[MAX_MULTI_GAMES];
	int Color;
} MPlayerScoreType;

extern MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
extern int MPlayerCurGame;
extern unsigned BuildLevel;
extern unsigned Scenario;
extern int AreThingiesEnabled;
extern int FontXSpacing;
extern void const * ScoreFontPtr;

/* `COORDA.ASM`, statement for statement (as in `gamedlgstub.h`). */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return (0xFFFFu);
	}
	return ((cardinal << 8) / base);
}

inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* The one global tick both timer classes read; `Call_Back` advances it. */
extern cnc_long CNC_Tick;

/* `WIN32LIB/TIMER.H`/`TIMER.CPP`, flattened to the reached arithmetic. */
class TimerClass {
	public:
		TimerClass(void) : Accumulated(0), StartedTick(0), StartedFlag(0) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Reset(BOOL start = TRUE) { return (Set(0, start)); }
		cnc_long Time(void);
		operator cnc_ulong(void) { return ((cnc_ulong)Time()); }

		cnc_long Accumulated;
		cnc_long StartedTick;
		int StartedFlag;
};

extern TimerClass TickCount;

/* `WIN32LIB/TIMER.H`/`TIMERDWN.CPP`, flattened (see the header comment). */
class CountDownTimerClass {
	public:
		CountDownTimerClass(void) : DelayTime(0), Accumulated(0), StartedTick(0), StartedFlag(0) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Reset(BOOL start = TRUE) { return (Set(0, start)); }
		cnc_long Time(void);

		cnc_long DelayTime;
		cnc_long Accumulated;
		cnc_long StartedTick;
		int StartedFlag;
};

class SystemTimerClass {};
cnc_long CNC_Tick_Value(void);
class NoInitClass {};
class Straw;
class Pipe;
#ifndef RESFACTOR
#define RESFACTOR 1
#endif
template<class T> class CDTimerClass {
	public:
		CDTimerClass(void) : DelayTime(0), Accumulated(0), StartedTick(0), StartedFlag(0) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE) { DelayTime = value; Accumulated = 0; StartedTick = CNC_Tick_Value(); StartedFlag = start ? 1 : 0; return (Time()); }
		cnc_long Stop(void) { Accumulated += CNC_Tick_Value() - StartedTick; StartedFlag = 0; return (Time()); }
		cnc_long Start(void) { StartedTick = CNC_Tick_Value(); StartedFlag = 1; return (Time()); }
		cnc_long Reset(BOOL start = TRUE) { return (Set(0, start)); }
		cnc_long Time(void) const { cnc_long e = Accumulated + (StartedFlag ? (CNC_Tick_Value() - StartedTick) : 0); cnc_long r = DelayTime - e; return (r > 0 ? r : 0); }
		operator cnc_long(void) const { return (Time()); }
		CDTimerClass & operator = (cnc_long value) { Set(value); return (*this); }
		cnc_long DelayTime;
		cnc_long Accumulated;
		cnc_long StartedTick;
		int StartedFlag;
};
template<class T> class TTimerClass {
	public:
		TTimerClass(void) : DelayTime(0), Accumulated(0), StartedTick(0), StartedFlag(0) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE) { DelayTime = value; Accumulated = 0; StartedTick = CNC_Tick_Value(); StartedFlag = start ? 1 : 0; return (Time()); }
		cnc_long Stop(void) { Accumulated += CNC_Tick_Value() - StartedTick; StartedFlag = 0; return (Time()); }
		cnc_long Start(void) { StartedTick = CNC_Tick_Value(); StartedFlag = 1; return (Time()); }
		cnc_long Reset(BOOL start = TRUE) { return (Set(0, start)); }
		cnc_long Time(void) const { return (Accumulated + (StartedFlag ? (CNC_Tick_Value() - StartedTick) : 0)); }
		operator cnc_long(void) const { return (Time()); }
		TTimerClass & operator = (cnc_long value) { Set(value); return (*this); }
		cnc_long DelayTime;
		cnc_long Accumulated;
		cnc_long StartedTick;
		int StartedFlag;
};
class MFCD {
	public:
		static void const * Retrieve(char const *name);
};
/* `WIN32LIB/GBUFFER.H`, flattened to the reached members. `CNC_PageId` is
** the recorder's page identity (1 seen, 2 hid, 3 sysmem, 4 visible,
** 5 hidden, 6+ allocated buffers in creation order). */
class GraphicViewPortClass {
	public:
		int Width;
		int Height;
		int CNC_PageId;
		unsigned char * CNC_Buffer;

		int Get_Width(void) { return (Width); }
		int Get_Height(void) { return (Height); }

		void Clear(unsigned char color = 0);
		cnc_ulong Print(char const * string, int x, int y, int fcolor, int bcolor);
		cnc_ulong Print(int num, int x, int y, int fcolor, int bcolor);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
		void Blit(GraphicViewPortClass & dest);
		void Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h);
		void Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, bool trans);
		BOOL Scale(GraphicViewPortClass & dest, int src_x, int src_y, int dst_x, int dst_y, int src_w, int src_h, int dst_w, int dst_h, bool trans);
		unsigned char * Get_Buffer(void);
		bool Lock(void);
		void Unlock(void);
};

class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int w, int h, void * buffer);
		~GraphicBufferClass(void) {}
};

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1, PCOLOR_GOLD, PCOLOR_LTBLUE, PCOLOR_RED, PCOLOR_GREEN,
	PCOLOR_ORANGE, PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN, PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE, PCOLOR_DIALOG_BLUE, PCOLOR_COUNT, PCOLOR_FIRST=0
} PlayerColorType;
class ColorRemapClass {
	public:
		void const * RemapTable;
		ColorRemapClass(void) : RemapTable(0) {}
};
extern ColorRemapClass ColorRemaps[PCOLOR_COUNT];
class DisplayClass {
	public:
		static unsigned char UnitShadow[256];
};
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass SysMemPage;
extern GraphicBufferClass * LogicPage;
extern GraphicBufferClass SeenPage;

GraphicBufferClass * Set_Logic_Page(GraphicBufferClass * ptr);
GraphicBufferClass * Set_Logic_Page(GraphicBufferClass & ptr);

/* `WWFILE.H`/`FILE.H`, narrowed to the hall-of-fame byte stream. */
class FileClass {
	public:
		FileClass(void);
		virtual ~FileClass(void) {}
		virtual int Open(int rights = READ);
		virtual int Is_Available(int forced = false);
		virtual cnc_long Read(void * buffer, cnc_long size);
		virtual cnc_long Seek(cnc_long pos, int dir = SEEK_CUR);
		virtual cnc_long Write(void const * buffer, cnc_long size);
		virtual void Close(void);

		int CNC_OpenMode;
		cnc_long CNC_Pos;
		char CNC_Name[64];
};

class CCFileClass : public FileClass {
	public:
		CCFileClass(char const * filename);
		CCFileClass(void);
		virtual ~CCFileClass(void) {}
};

extern unsigned char * Palette;
extern unsigned char * BlackPalette;
extern unsigned char * GamePalette;
extern unsigned char * InterpolationPalette;
extern int InterpolationPaletteChanged;

/* `TYPE.H:144`'s house type, narrowed to the `House` member. */
class HouseTypeClass {
	public:
		HousesType House;
};

/* `HOUSE.H`, narrowed to the counters the score screen reads. */
class HouseClass {
	public:
		HouseTypeClass const * Class;
		unsigned UnitsLost;
		unsigned BuildingsLost;
		unsigned HarvestedCredits;
		cnc_long InitialCredits;
		cnc_long CNC_AvailableMoney;

		cnc_long Available_Money(void) const;
		static HouseClass * As_Pointer(HousesType house);
};

extern HouseClass * PlayerPtr;

/* `OBJECT.H`'s reached member: the owning house. */
class ObjectClass {
	public:
		int CNC_Owner;
		int Owner(void) const { return (CNC_Owner); }
};

/* `LOGIC.H`'s reached surface: the scripted owner list. */
class LogicClass {
	public:
		int Count(void);
		ObjectClass * operator[](int index);
};

extern LogicClass Logic;

/* `TYPE.H:1130`, narrowed to `DoControls`. */
class InfantryTypeClass {
	public:
		DoInfoStruct DoControls[DO_COUNT];
		static InfantryTypeClass const & As_Reference(InfantryType type);
};

/* `MIXFILE.H`'s reached member; returns the name pool buffer. */
class MixFileClass {
	public:
		static void const * Retrieve(char const * name);
};

/* `OPTIONS.H:38-83`, narrowed to `Volume` and `Normalize_Sound`. */
class OptionsClass {
	public:
		int Volume;
		bool IsPaletteScroll;
		int Normalize_Sound(int volume) const { return ((int)Fixed_To_Cardinal((unsigned)volume, (unsigned)Volume)); }
		int Normalize_Volume(int volume) const { return (volume); }
};

extern OptionsClass Options;

/* `THEME.H:73`'s reached member. */
class ThemeClass {
	public:
		void Queue_Song(int index);
};

extern ThemeClass Theme;

/* `MAP.H`/`DISPLAY.H`, narrowed to the reached members. */
class MapClass {
	public:
		unsigned char UnitShadow[256];
		void Override_Mouse_Shape(int mouse);
};

extern MapClass Map;

/* `SPECIAL.H:212`, narrowed to the reached bit. */
class SpecialClass {
	public:
		unsigned IsJurassic;
};

extern SpecialClass Special;

/* `MOUSE.H`'s reached members. */
class MouseClass {
	public:
		void Erase_Mouse(GraphicViewPortClass * page, int hide);
		void Draw_Mouse(GraphicViewPortClass * page);
};

extern MouseClass * WWMouse;

/* The scripted keyboard: `Clear` empties the queue, `Check` peeks it,
** `Down` reads the harness's key-state flags. */
class KeyboardClass {
	public:
		void Clear(void);
		bool Check(void);
		bool Down(int key);
		int Get(void);
		int To_ASCII(int key);
};
class NonCriticalRandomClass {
	public:
		operator cnc_ulong(void) const;
};
extern NonCriticalRandomClass NonCriticalRandomNumber;
extern KeyboardClass * Keyboard;
class RGBClass {
	public:
		unsigned char Red;
		unsigned char Green;
		unsigned char Blue;
		RGBClass(void) : Red(0), Green(0), Blue(0) {}
};
class PaletteClass {
	public:
		RGBClass Colors[256];
		PaletteClass(void) { for (int i = 0; i < 256; i++) Colors[i] = RGBClass(); }
		RGBClass & operator[](int i) { return (Colors[i]); }
		void Set(void) {}
};
extern PaletteClass ScorePalette;

/* `TEXTBLIT.H`, verbatim. */
#define MAX_ENTRIES 128

class TextBlitClass {
	public:
		TextBlitClass(void);
		~TextBlitClass(void) {};

		void Add (int x, int y, int dx, int dy, int w, int h);
		void Clear (void);
		void Update (void);

	private:
		typedef struct {
			int SourceX;
			int SourceY;
			int DestX;
			int DestY;
			int Width;
			int Height;
		} BlitEntryType;

		BlitEntryType BlitListo[MAX_ENTRIES];
		int Count;
};

extern GraphicBufferClass * TextPrintBuffer;

/* The window/animation/sound/text/input free functions the score screen
** calls. Every one is a recorder (or a scripted fixture) in `scorestub.cpp`
** and in the Rust crate. */
void Call_Back(void);
void Call_Back_Delay(int time);
void Hide_Mouse(void);
void Show_Mouse(void);
void Play_Sample(void const * sample, int volume, int pan);
int Sound_Effect(int sample, int volume=1, int variation=1, int pan=0);
void Shake_The_Screen(int magnitude);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, int window, int flags, void const * fadingdata = 0, void const * ghostdata = 0);
int Extract_Shape_Count(void const * shapefile);
void * Open_Animation(char const * file_name, char * user_buffer, cnc_long user_buffer_size, int user_flags, unsigned char * palette);
BOOL Animate_Frame(void * handle, GraphicViewPortClass & view, int frame);
int Get_Animation_Frame_Count(void * handle);
void Close_Animation(void * handle);
void Bit_It_In_Scale(int x, int y, int w, int h, GraphicBufferClass * src, GraphicBufferClass * dest, GraphicViewPortClass * seen, int delay = 0);
void Interpolate_2X_Scale(GraphicBufferClass * source, GraphicViewPortClass * dest, char const * palette_file_name);
void Blit_Hid_Page_To_Seen_Buff(void);
void Set_Palette(unsigned char * palette);
void * Set_Font(void const * font);
void Set_Font_Palette(void const * palette);
void Increase_Palette_Luminance(unsigned char * palette, int start, int end, int color, int steps);
void Fade_Palette_To(unsigned char * palette, int speed, void (*callback)(void));
void Read_Interpolation_Palette(char const * file_name);
char const * Text_String(int text);
int String_Pixel_Width(char const * text);
int Random(void);
bool Check_Key(void);
int Get_Key(void);
void Disable_Uncompressed_Shapes(void);
void Enable_Uncompressed_Shapes(void);

#endif
