// The closure `REDALERT/OPTIONS.CPP` needs from the object model.
//
// The unit is the options store: the constructor's `fixed` defaults, the
// eight settings, the hotkey table, `Load_Settings`/`Save_Settings`, `Set`,
// `Normalize_Delay` and the palette rebuild (`OPTIONS.CPP`). It reaches the
// `fixed` class (`FIXED.H`), the palette/HSV/RGB colour classes
// (`PALETTEC.H`, `RGB.H`, `HSV.H`), `INIClass`, `CCFileClass`, `Theme` and
// the sound layer. `optionsstub.h` supplies all of them with the shipped
// bodies verbatim where the arithmetic is reached:
//
//   * `fixed` is `FIXED.H` plus the two out-of-line constructor bodies
//     (`FIXED.CPP:56-63,109-160`);
//   * `PaletteClass`/`RGBClass`/`HSVClass` are the shipped headers plus the
//     two conversion operators (`RGB.CPP:139-227`, `HSV.CPP:135-179`),
//     `PaletteClass::operator=` and a recorded `Set`;
//   * `INIClass`, `CCFileClass`, `Theme` and the sound/palette calls are
//     recorders (`optionsstub.cpp` for C++, `rust/cnc_options` for Rust).
//
// `KeyNumType` and the hotkey enumerators are the shipped `KEY.H` (the
// non-Win32 prepared copy, with its `keyboard.h` include routed at the
// extracted header), so the constructor's key defaults are the real values.

#ifndef OPTIONSSTUB_H
#define OPTIONSSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <ctype.h>
#include <stdlib.h>

#include "fixed.h"
#include "hsv.h"
#include "rgb.h"
#include "palettec.h"
#include "keyboard.h"

#ifndef NULL
#define NULL 0
#endif

// `REDALERT/DEFINES.H:126` defines `FIXIT_VERSION_3` unconditionally in the
// shipped build (the version-3 reunification changes). The options unit's
// `MultiScoreVolume` field and its INI read/write are gated on it
// (`OPTIONS.H:84`, `OPTIONS.CPP:93,582,738,744`), so the extraction must
// define it or the shipped field is compiled out of both sides.
#define FIXIT_VERSION_3

// `DEFINES.H:503,3596` and `DEFINES.H:3220`'s enumerator (VOC_NONE = -1, so
// the 64th enumerator is 62).
#define CONFIG_FILE_NAME "REDALERT.INI"
#define CC_MOUSE_COLOR 16
#define VOC_BEEP 62

// `FIXED.CPP:56-63`, body verbatim.
inline fixed::fixed(int numerator, int denominator)
{
	if (denominator == 0) {
		Data.Raw = 0U;
	} else {
		Data.Raw = (unsigned int)(((unsigned __int64)numerator * PRECISION) / denominator);
	}
}

// `FIXED.CPP:109-160`, body verbatim.
inline fixed::fixed(char const * ascii)
{
	if (ascii == NULL) {
		Data.Raw = 0U;
		return;
	}

	char const * wholepart = ascii;

	while (isspace(*ascii)) {
		ascii++;
	}

	char const * tptr = ascii;
	while (isdigit(*tptr)) {
		tptr++;
	}

	if (*tptr == '%') {
		Data.Raw = (unsigned int)(((unsigned __int64)atoi(ascii) * PRECISION) / 100ULL);
	} else {
		Data.Composite.Whole = Data.Composite.Fraction = 0U;
		if (wholepart && *wholepart != '.') {
			Data.Composite.Whole = (unsigned short)atoi(wholepart);
		}

		const char * fracpart = strchr(ascii, '.');
		if (fracpart) fracpart++;
		if (fracpart) {
			unsigned int frac = (unsigned int)atoi(fracpart);

			int len = 0;
			unsigned base = 1;
			char const * fptr = fracpart;
			while (isdigit(*fptr)) {
				fptr++;
				len++;
				base *= 10U;
			}

			Data.Composite.Fraction = (unsigned short)(((unsigned __int64)frac * PRECISION) / base);
		}
	}
}

// `RGB.CPP:139-227`, body verbatim: the RGB to HSV conversion.
inline RGBClass::operator HSVClass (void) const
{
	int hue;
	int saturation;
	int value;

	int red = Red_Component();
	int green = Green_Component();
	int blue = Blue_Component();

	hue = 0;

	value = (red > green) ? red : green;
	if (blue > value) value = blue;

	int white = (red < green) ? red : green;
	if (blue < white) white = blue;

	saturation = 0;
	if (value) {
		saturation = ((value - white) * 255) / value;
	}

	if (saturation != 0) {
		unsigned int tmp = value - white;
		unsigned int r1 = ((value - red) * 255) / tmp;
		unsigned int g1 = ((value - green) * 255) / tmp;
		unsigned int b1 = ((value - blue) * 255) / tmp;

		if (value == red) {
			if (white == green) {
				tmp = 5 * 256 + b1;
			} else {
				tmp = 1 * 256 - g1;
			}
		} else {
			if (value == green) {
				if (white == blue) {
					tmp = 1 * 256 + r1;
				} else {
					tmp = 3 * 256 - b1;
				}
			} else {
				if (white == red) {
					tmp = 3 * 256 + g1;
				} else {
					tmp = 5 * 256 - r1;
				}
			}
		}

		hue = tmp / 6;
	}

	return(HSVClass(hue, saturation, value));
}

// `HSV.CPP:135-179`, body verbatim: the HSV to RGB conversion.
inline HSVClass::operator RGBClass (void) const
{
	unsigned int i;
	unsigned int f;
	unsigned int tmp;
	unsigned int values[7];

	int hue = Hue_Component();
	int saturation = Saturation_Component();
	int value = Value_Component();
	int red, green, blue;

	hue *= 6;
	f = hue % 255;

	values[1] =
	values[2] = value;

	tmp = (saturation * f) / 255;
	values[3] = (value * (255 - tmp)) / 255;

	values[4] =
	values[5] = (value * (255 - saturation)) / 255;

	tmp = 255 - (saturation * (255 - f)) / 255;
	values[6] = (value * tmp) / 255;

	i = hue / 255;

	i += (i > 4) ? -4 : 2;
	red = values[i];

	i += (i > 4) ? -4 : 2;
	blue = values[i];

	i += (i > 4) ? -4 : 2;
	green = values[i];

	return(RGBClass(red, green, blue));
}

// `PALETTEC.H`'s copy assignment, and the palette install reduced to a
// recorder (`PALETTEC.CPP:174-180,383-450`).
inline int PaletteClass::operator == (PaletteClass const & palette) const
{
	return(memcmp(&Palette[0], &palette.Palette[0], sizeof(Palette)) == 0);
}

inline PaletteClass & PaletteClass::operator = (PaletteClass const & palette)
{
	if (this == &palette) return(*this);
	for (int index = 0; index < COLOR_COUNT; ++index) {
		Palette[index] = palette.Palette[index];
	}
	return(*this);
}

void CNC_Record_SetPalette(void);

inline void PaletteClass::Set(int, void (*)(void)) const
{
	CNC_Record_SetPalette();
}

// The four engine palette objects (`GLOBALS.CPP`); a static definition keeps
// the translation self-contained.
static PaletteClass OriginalPalette;
static PaletteClass InGamePalette;
static PaletteClass CCPalette;

// `SOUND.H`'s score/effect calls.
void Set_Score_Vol(int volume);
void Sound_Effect(int voc);
void Sound_Effect(int voc, int volume);

#define Bound(v, lo, hi) (((v) < (lo)) ? (lo) : (((v) > (hi)) ? (hi) : (v)))

extern int SlowPalette;

// `fixed` saturating subtraction, as `OPTIONS.CPP:264,291` uses it.
inline fixed Sub_Saturate(fixed value, int amount)
{
	fixed under = fixed(amount);
	if ((unsigned)value < (unsigned)under) {
		return(fixed(0));
	}
	return(fixed((unsigned)value - (unsigned)under));
}

// `THEME.H`'s one query.
int CNC_Theme_Still_Playing(void);
class ThemeClass {
	public:
		int Still_Playing(void) { return CNC_Theme_Still_Playing(); }
};
static ThemeClass Theme;

// `SESSION.H:118-127,459,519`: the session-type word. `OPTIONS.CPP:739`'s
// FIXIT_VERSION_3 save guard reads `Session.Type == GAME_NORMAL` to decide
// whether `ScoreVolume` is saved (non-multiplayer only), while
// `MultiplayerScoreVolume` is always saved. Reduced to the shipped member
// and enumerator order. Unlike `Theme` above (whose state rides a recorder
// call), `Session.Type` is read directly by member access, so it must be
// one extern instance -- a header `static` would give every TU its own.
typedef enum GameType {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

class SessionClass {
	public:
		SessionClass(void) : Type(GAME_NORMAL) {}
		GameType Type;
};
extern SessionClass Session;

// `CCFILE.H`'s four calls, reduced to recorders.
class CCFileClass {
	public:
		CCFileClass(void) {}
		CCFileClass(char const *name) {Set_Name(name);}
		int Is_Available(void);
		int Read(void *buffer, int size);
		int Write(void *buffer, int size);
		void Close(void);
		void Set_Name(char const *name);

	private:
		char const *Name;
};

// `INI.CPP`'s INI database, reduced to recorders.
class INIClass {
	public:
		INIClass(void) {}

		int Load(CCFileClass &file);
		int Save(CCFileClass &file);

		int Get_Int(char const *section, char const *entry, int def);
		fixed Get_Fixed(char const *section, char const *entry, fixed def);
		int Get_Bool(char const *section, char const *entry, int def);

		void Put_Int(char const *section, char const *entry, int value);
		void Put_Fixed(char const *section, char const *entry, fixed value);
		void Put_Bool(char const *section, char const *entry, int value);
};

// The recorders the inline bodies above call (`optionsstub.cpp` / the crate).
int CNC_File_Is_Available(void);
int CNC_File_Read(void *buffer, int size);
int CNC_File_Write(void *buffer, int size);
void CNC_File_Close(void);
void CNC_File_Set_Name(char const *name);
int CNC_INI_Load(void);
int CNC_INI_Save(void);
int CNC_INI_Get_Int(char const *section, char const *entry, int def);
unsigned CNC_INI_Get_Fixed_Bits(char const *section, char const *entry, unsigned def);
int CNC_INI_Get_Bool(char const *section, char const *entry, int def);
void CNC_INI_Put_Int(char const *section, char const *entry, int value);
void CNC_INI_Put_Fixed(char const *section, char const *entry, unsigned value);
void CNC_INI_Put_Bool(char const *section, char const *entry, int value);

inline unsigned Fixed_Raw(fixed value)
{
	unsigned raw;
	memcpy(&raw, &value, sizeof(raw));
	return(raw);
}

inline fixed Fixed_From_Raw(unsigned raw)
{
	fixed value;
	memcpy(&value, &raw, sizeof(raw));
	return(value);
}

// The inline definitions, after the recorders they call.
inline int CCFileClass::Is_Available(void) {return(CNC_File_Is_Available());}
inline int CCFileClass::Read(void *buffer, int size) {return(CNC_File_Read(buffer, size));}
inline int CCFileClass::Write(void *buffer, int size) {return(CNC_File_Write(buffer, size));}
inline void CCFileClass::Close(void) {CNC_File_Close();}
inline void CCFileClass::Set_Name(char const *name) {Name = name; CNC_File_Set_Name(name);}

inline int INIClass::Load(CCFileClass &) {return(CNC_INI_Load());}
inline int INIClass::Save(CCFileClass &) {return(CNC_INI_Save());}
inline int INIClass::Get_Int(char const *section, char const *entry, int def)
{
	return(CNC_INI_Get_Int(section, entry, def));
}
inline fixed INIClass::Get_Fixed(char const *section, char const *entry, fixed def)
{
	return(Fixed_From_Raw(CNC_INI_Get_Fixed_Bits(section, entry, Fixed_Raw(def))));
}
inline int INIClass::Get_Bool(char const *section, char const *entry, int def)
{
	return(CNC_INI_Get_Bool(section, entry, def));
}
inline void INIClass::Put_Int(char const *section, char const *entry, int value)
{
	CNC_INI_Put_Int(section, entry, value);
}
inline void INIClass::Put_Fixed(char const *section, char const *entry, fixed value)
{
	CNC_INI_Put_Fixed(section, entry, Fixed_Raw(value));
}
inline void INIClass::Put_Bool(char const *section, char const *entry, int value)
{
	CNC_INI_Put_Bool(section, entry, value);
}

#endif
