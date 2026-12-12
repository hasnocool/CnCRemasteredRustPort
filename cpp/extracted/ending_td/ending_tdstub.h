#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/ENDING.CPP` needs from the object model.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model, and `textblit.h`. Measured with
// `tools/measure_units.py --defines shipped`: 150 own live lines, and the
// `*Class` set is `CCFileClass`, `CountDownTimerClass`, `GraphicBufferClass`
// and `ScorePrintClass`. Every one is reached through the handful of members
// declared below; there is no opaque object model behind them. The Red Alert
// twin (`REDALERT/ENDING.CPP`) has its whole body under `#ifdef NEVER`, so
// there is no translated twin to reuse -- this stub is built fresh.
//
// What the closure provides:
//
//   * `Play_Movie` -- `FUNCTION.H:348`, `(char const *, ThemeType, bool)`.
//   * `Fade_Palette_To` -- `WIN32LIB/PALETTE.H:51`; `FADE_PALETTE_MEDIUM` is
//     `TIMER_SECOND/4` (`DEFINES.H:2153`) and `TIMER_SECOND` is 60
//     (`DEFINES.H:2149`).
//   * `CCFileClass::Is_Available` -- `CCFILE.H:56`, the trailer probe.
//   * `CountDownTimerClass` -- `WIN32LIB/TIMER.H:97-116`, the three-second
//     delay loop.
//   * `GraphicBufferClass` -- `WIN32LIB/GBUFFER.H:364-371`; `New`,
//     `Get_Width`/`Get_Height`, `Clear`, `Blit`, `Scale`, `Fill_Rect` and
//     `Get_Buffer` are the reached members. `SeenBuff`, `HidPage` and
//     `SysMemPage` are `EXTERNS.H:361-365`.
//   * `ScorePrintClass` -- `SCORE.H:117-126`, the "choose a target" text;
//     `Alloc_Object` (`FUNCTION.H:681`) and the `ScoreObjs` pool
//     (`SCORE.H:151-152`, `MAXSCOREOBJS` 8).
//   * `Keyboard` -- `JSHELL.H:43-55`'s static wrappers over the key buffer;
//     `_Kbd` is `WIN32LIB/KEYBOARD.H:659` and `MouseQX`/`MouseQY` are its
//     queued mouse position (`:92-93`).
//   * Sample calls -- `WIN32LIB/AUDIO.H:123-133`: `Load_Sample`,
//     `Free_Sample`, `Play_Sample`, `Is_Sample_Playing`.
//   * Palette and mouse helpers -- `Set_Palette`, `Increase_Palette_Luminance`,
//     `Read_Interpolation_Palette`, `Interpolate_2X_Scale`, `Hide_Mouse`,
//     `Show_Mouse`, `Wait_Vert_Blank`, `Clear_KeyBuffer`, `Call_Back`,
//     `Call_Back_Delay`, `Set_Font`; the globals are `EXTERNS.H`.
//   * `KN_LMOUSE` is `KA_LMOUSE` = `VK_LBUTTON|WWKEY_VK_BIT` = 0x1001 and
//     `KN_RLSE_BIT` is `WWKEY_RLS_BIT` = 0x800 (`WIN32LIB/KEYBOARD.H:41,518`).
//     `TXT_SEL_TARGET` is 675 (`CONQUER.H:691`).
//
// The display, movie, sample, input and file calls are declared here and
// defined in `ending_tdstub.cpp` as recorders, so the differential harness
// observes the shipped arguments without a screen or a sound card.
#ifndef ENDING_TDSTUB_H
#define ENDING_TDSTUB_H

#include <stddef.h>
#include <stdio.h>

#define TIMER_SECOND 60
#define FADE_PALETTE_MEDIUM (TIMER_SECOND / 4)
#define MAXSCOREOBJS 8
#define TXT_SEL_TARGET 675
#define TRUE 1
#define FALSE 0

/* `DEFINES.H:347-352`'s `ThemeType : char`; only `THEME_NONE` is reached. */
typedef enum ThemeType : char {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1
} ThemeType;

/* `WIN32LIB/KEYBOARD.H:41,518,587,654`: the two mask values the click test
** uses. `KN_LMOUSE` is `VK_LBUTTON | WWKEY_VK_BIT` = 0x1001. */
typedef enum KeyNumType {
	KN_RLSE_BIT = 0x800,
	KN_LMOUSE = 0x1001
} KeyNumType;

/* `CCFILE.H:49-57`, narrowed to the trailer probe. */
class CCFileClass {
	public:
		CCFileClass(char const *filename);
		~CCFileClass(void);
		int Is_Available(int forced = FALSE);

		char const *Name;
};

/* `WIN32LIB/TIMER.H:97-116`, narrowed to the set/time pair. */
class CountDownTimerClass {
	public:
		CountDownTimerClass(void);
		~CountDownTimerClass(void);
		cnc_long Set(cnc_long set, int start = TRUE);
		cnc_long Time(void);

		cnc_long DelayTime;
};

/* `WIN32LIB/GBUFFER.H:364-371`, flattened from
** `GraphicViewPortClass` + `BufferClass` to the reached surface. */
class GraphicBufferClass {
	public:
		GraphicBufferClass(int w, int h, void *buffer = 0);
		~GraphicBufferClass(void);

		int Get_Width(void);
		int Get_Height(void);
		void *Get_Buffer(void);
		void Clear(void);
		void Blit(GraphicBufferClass &dest);
		void Scale(GraphicBufferClass &dest, int src_x, int src_y, int dst_x,
			int dst_y, int src_w, int src_h, int dst_w, int dst_h);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);

		int Width;
		int Height;
		void *Buffer;
};

extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass SysMemPage;

extern GraphicBufferClass *PseudoSeenBuff;
extern GraphicBufferClass *TextPrintBuffer;

/* `TEXTBLIT.H:34-50`, narrowed to the one reached static and global. */
class TextBlitClass {
	public:
		void Clear(void);
};

extern TextBlitClass BlitList;

/* `SCORE.H:117-126`, flattened: the animating text object the ending screen
** allocates and frees. */
class ScorePrintClass {
	public:
		ScorePrintClass(void const *string, int xpos, int ypos,
			void const *palette, int background = 0);
		~ScorePrintClass(void);
};

extern ScorePrintClass *ScoreObjs[MAXSCOREOBJS];

int Alloc_Object(ScorePrintClass *obj);

/* `SCORE.H:41-56`, narrowed to the one reached member. */
class ScoreClass {
	public:
		void Presentation(void);
};

extern ScoreClass Score;

/* `JSHELL.H:43-55`'s static key-buffer wrappers. */
class Keyboard {
	public:
		static int Get(void);
		static int Check(void);
		static void Clear(void);
};

/* `WIN32LIB/KEYBOARD.H:47-93,659`, narrowed to the queued mouse position. */
class WWKeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
};

extern WWKeyboardClass *_Kbd;

/* The globals the unit reads or writes (`EXTERNS.H:114,127,180,198-200,361-365`). */
extern bool TempleIoned;
extern bool InterpolationPaletteChanged;
extern unsigned char *InterpolationPalette;
extern unsigned char *BlackPalette;
extern unsigned char *Palette;
extern void const *ScoreFontPtr;
extern int FontXSpacing;
extern int PreserveVQAScreen;

/* `FUNCTION.H:348`, `WIN32LIB/PALETTE.H:51`, `MOUSE.H:114-115`,
** `WIN32LIB/MISC.H:60`, `WIN32LIB/FONT.H:64,103`. */
void Play_Movie(char const *name, ThemeType theme = THEME_NONE, bool clrscrn = true);
void Fade_Palette_To(void *palette1, unsigned int delay, void (*callback)());
void Call_Back(void);
void Call_Back_Delay(int time);
void Hide_Mouse(void);
void Show_Mouse(void);
void Wait_Vert_Blank(void);
void Set_Palette(void *palette);
void Increase_Palette_Luminance(unsigned char *palette, int red, int green,
	int blue, int cap);
void Read_Interpolation_Palette(char const *palette_file_name);
void Interpolate_2X_Scale(GraphicBufferClass *source, GraphicBufferClass *dest,
	char const *palette_file_name);
void *Set_Font(void const *fontptr);
void Clear_KeyBuffer(void);

/* `FUNCTION.H:519-520`: the loader, with the shipped three-argument form the
** unit's `SATSEL.CPS` call uses and the four-argument form `ATTRACT2.CPS`
** uses. */
cnc_long Load_Uncompress(CCFileClass const &file, GraphicBufferClass &uncomp_buff,
	GraphicBufferClass &dest_buff);
cnc_long Load_Uncompress(CCFileClass const &file, GraphicBufferClass &uncomp_buff,
	GraphicBufferClass &dest_buff, void *reserved_data);
void *Load_Alloc_Data(CCFileClass const &file);

/* `WIN32LIB/AUDIO.H:123-133`. */
void *Load_Sample(char const *filename);
void Free_Sample(void const *sample);
int Play_Sample(void const *sample, int priority = 0xFF, int volume = 0xFF,
	signed short panloc = 0);
int Is_Sample_Playing(void const *sample);

/* `FUNCTION.H:774`: the system-string lookup. */
char const *Text_String(int string);

#endif
