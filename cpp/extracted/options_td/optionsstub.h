#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/OPTIONS.CPP` needs from the object model.
//
// The unit is the options store: the constructor's defaults, the eight
// settings, `Load_Settings`/`Save_Settings`, `Set`, `Normalize_Delay` and the
// palette fixup (`OPTIONS.CPP`). Everything it reaches that is not that store
// is here:
//
//   * `Bound`, the two COORDA.ASM conversions (`COORDA.H:73,117` bodies
//     verbatim), `TIMER_SECOND`/`TICKS_PER_SECOND` (`DEFINES.H:2146,2149`);
//   * the sound/palette layer (`Set_Score_Vol`, `Sound_Effect`,
//     `Set_Palette`, `InMainLoop`);
//   * `CCFileClass` (`CCFILE.H`) reduced to the four calls the unit makes;
//   * the INI staging-buffer readers/writers (`INI.CPP`) and `Obfuscate`
//     (`INIT.CPP:2896`), reduced to recorders -- their text formatting is not
//     this unit's arithmetic;
//   * the `SpecialClass` bits `Load_Settings` sets and the two globals it
//     writes (`SPECIAL.H`, `DEFINES.H`).
//
// `options.h` carries no includes; `tools/prepare_options_td.py` puts this
// stub after its guard and routes the umbrella at the header. The recorder
// bodies are in `optionsstub.cpp` (C++) and `rust/cnc_options_td` (Rust).

#ifndef OPTIONSSTUB_H
#define OPTIONSSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define TRUE 1
#define FALSE 0
#ifndef NULL
#define NULL 0
#endif


// `DEFINES.H:2146,2149`.
#define TICKS_PER_SECOND 15
#define TIMER_SECOND 60

// `DEFINES.H:138-149`.
#define PARM_TRUENAME   0xB1A34435
#define PARM_6PLAYER    0x9CAFC93B
#define PARM_3POINT     0x03552894
#define PARM_SCORE      0x7FDE2C33
#define PARM_COMBAT     0xDC57C4B2
#define PARM_TREETARGET 0x00AB6BEF
#define PARM_BIB        0xF7867BF0
#define PARM_MCV        0x104DF10F
#define PARM_HELIPAD    0x53EBECBC
#define PARM_IQ         0x9E3881B8
#define PARM_SQUISH     0x4EA2FBDF
#define PARM_HUMAN      0xACB58F61
#define PARM_SCROLLING  0xC084AE82

// `SOUND.H`'s first VOC id used for the volume feedback.
#define VOC_BLEEPY3 5

// `DEFINES.H`'s clamp, as the shipped template spells it.
#define Bound(v, lo, hi) (((v) < (lo)) ? (lo) : (((v) > (hi)) ? (hi) : (v)))

// `COORDA.H:73,117`, bodies verbatim (the non-assembler semantics).
inline unsigned int Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return(0xFFFF);
	}
	return((unsigned int)((cardinal << 8) / base));
}

inline unsigned int Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	unsigned int result = base * fixed;
	result += 0x80;
	if (result & 0xFF000000u) {
		return(0xFFFF);
	}
	return((unsigned int)(result >> 8));
}

// The sound/palette layer.
void Set_Score_Vol(int volume);
void Sound_Effect(int voc, void *data);
void Set_Palette(void *palette);
extern int InMainLoop;

// The shipped palette storage the fixup passes around.
extern unsigned char OriginalPalette[768];
extern unsigned char GamePalette[768];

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

// The INI staging buffer the load/save passes through (`INI.CPP`).
extern char _ShapeBuffer[];
extern int _ShapeBufferSize;

// `INI.CPP`'s four calls, reduced to recorders.
int WWGetPrivateProfileInt(char const *section, char const *entry, int def,
	char const *buffer);
int WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *output, int size, char const *buffer);
void WWWritePrivateProfileInt(char const *section, char const *entry, int value,
	char *buffer);

// `INIT.CPP:2896`: the pass-phrase hash, reduced to a recorder.
cnc_long Obfuscate(char const *string);

// `SPECIAL.H`: the bits `Load_Settings` sets.
class SpecialClass {
	public:
		unsigned char IsNamed;
		unsigned char IsThreePoint;
		unsigned char IsSeparate;
		unsigned char IsMCVDeploy;
		unsigned char IsRoad;
		unsigned char IsTreeTarget;
		unsigned char IsDefenderAdvantage;
		unsigned char IsVariation;
		unsigned char IsSmartDefense;
		unsigned char IsScatter;
		unsigned char IsGross;
		unsigned char IsJuvenile;
		unsigned char IsScrollMod;
};

extern SpecialClass Special;
extern int MPlayerMax;
extern int SlowPalette;

#endif
