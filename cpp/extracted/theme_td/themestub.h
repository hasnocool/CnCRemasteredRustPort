// The closure `TIBERIANDAWN/THEME.CPP` needs from the object model.
//
// `THEME.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. The unit itself is `ThemeClass`: the 37-row score table, the
// constructor and the fourteen members. What the closure supplies:
//
//   * `ThemeType` (`DEFINES.H:349-392`) with the shipped enumerator order, so
//     `THEME_COUNT` is 37, `THEME_LAST` is `THEME_BFEARED` 33 and
//     `THEME_PICK_ANOTHER`/`THEME_NONE` are -2/-1.
//   * the `TXT_THEME_*` text ids (`CONQUER.H:207-736`).
//   * `CCFileClass::Is_Available` as a recorder: the unit asks whether a score
//     file exists, so the harness scripts the answer.
//   * `_makepath` as the shipped two-component construction (`fname` + `ext`).
//   * `Text_String`, `stricmp`, `strstr` and a self-contained
//     `Sim_Random_Pick` so both sides see the same shuffle.
//   * the audio surface and the option/play globals, plus the Tiberian Dawn
//     special options (`Special.IsVariation`, `Special.IsJurassic`) and the
//     solo-play gate (`GameToPlay`, `Scenario`).
//
// Shipped values pinned here: `TIMER_SECOND` 60 (`DEFINES.H:2149`),
// `_MAX_FNAME`/`_MAX_EXT` 256, `THEME_COUNT` 37 and `THEME_LAST` 33.
#ifndef THEMESTUB_H
#define THEMESTUB_H

#include <stddef.h>
#include <string.h>

#ifndef _MAX_FNAME
#define _MAX_FNAME 256
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 256
#endif

// `DEFINES.H:2149`.
#define TIMER_SECOND 60

// `DEFINES.H:349-392`: 37 scores, `THEME_LAST` is `THEME_BFEARED`.
typedef enum ThemeType : char {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_AIRSTRIKE,
	THEME_80MX,
	THEME_CHRG,
	THEME_CREP,
	THEME_DRIL,
	THEME_DRON,
	THEME_FIST,
	THEME_RECON,
	THEME_VOICE,
	THEME_HEAVYG,
	THEME_J1,
	THEME_JDI_V2,
	THEME_RADIO,
	THEME_RAIN,
	THEME_AOI,
	THEME_CCTHANG,
	THEME_DIE,
	THEME_FWP,
	THEME_IND,
	THEME_IND2,
	THEME_JUSTDOIT,
	THEME_LINEFIRE,
	THEME_MARCH,
	THEME_MECHMAN,
	THEME_NOMERCY,
	THEME_OTP,
	THEME_PRP,
	THEME_ROUT,
	THEME_HEART,
	THEME_STOPTHEM,
	THEME_TROUBLE,
	THEME_WARFARE,
	THEME_BFEARED,
	THEME_IAM,
	THEME_WIN1,
	THEME_MAP1,
	THEME_VALKYRIE,

	THEME_COUNT,
	THEME_LAST = THEME_BFEARED,
	THEME_FIRST = 0
} ThemeType;

// The shipped source increments `ThemeType` (`THEME.CPP:224,485,513,563`);
// MSVC accepts it as an extension, so the closure supplies the operator.
inline ThemeType operator++(ThemeType & value)
{
	value = (ThemeType)((int)value + 1);
	return value;
}

inline ThemeType operator++(ThemeType & value, int)
{
	ThemeType old = value;
	value = (ThemeType)((int)value + 1);
	return old;
}

// `CONQUER.H:207-736`.
#define TXT_THEME_AIRSTRIKE 627
#define TXT_THEME_HEAVYG    628
#define TXT_THEME_J1        629
#define TXT_THEME_JDI_V2    630
#define TXT_THEME_RADIO     631
#define TXT_THEME_RAIN      632
#define TXT_THEME_IND2      633
#define TXT_THEME_HEART     634
#define TXT_THEME_VALK      645
#define TXT_THEME_CHRG      712
#define TXT_THEME_DRON      713
#define TXT_THEME_FIST      714
#define TXT_THEME_CREP      715
#define TXT_THEME_80MX      716
#define TXT_THEME_DRIL      717
#define TXT_THEME_RECON     719
#define TXT_THEME_VOICE     720

#define TXT_THEME_AOI       191
#define TXT_THEME_TROUBLE   192
#define TXT_THEME_IND       193
#define TXT_THEME_ROUT      194
#define TXT_THEME_OTP       195
#define TXT_THEME_PRP       196
#define TXT_THEME_JUSTDOIT  197
#define TXT_THEME_LINEFIRE  198
#define TXT_THEME_MARCH     199
#define TXT_THEME_STOPTHEM  200
#define TXT_THEME_CCTHANG   201
#define TXT_THEME_BEFEARED  202
#define TXT_THEME_WARFARE   203
#define TXT_THEME_FWP       204
#define TXT_THEME_DIE       205
#define TXT_THEME_NOMERCY   206
#define TXT_THEME_TARGET    207
#define TXT_THEME_IAM       208
#define TXT_THEME_WIN1      209

// `DEFINES.H`'s game type / session enum.
#define GAME_NORMAL 0

// `OPTIONS.H:77-90`, narrowed to the members the theme engine reads.
class GameOptionsClass {
	public:
		unsigned char ScoreVolume;
		unsigned IsScoreRepeat : 1;
		unsigned IsScoreShuffle : 1;
};

extern GameOptionsClass Options;
extern bool ScoresPresent;
extern int SampleType;
extern bool Debug_Quiet;

// `SPECIAL.H:212-217`'s two flags `Is_Allowed` reads.
class SpecialClass {
	public:
		bool IsVariation;
		bool IsJurassic;
};

extern SpecialClass Special;

// `EXTERNS.H:201,216`.
extern unsigned Scenario;
extern int GameToPlay;

// `AUDIO.H`'s streaming surface, declarations only. The harness records them.
int File_Stream_Sample_Vol(char const * filename, int volume, bool real_time_start = false);
void Sound_Callback(void);
void Stop_Sample(int handle);
int Sample_Status(int handle);
void Fade_Sample(int handle, int ticks);

extern "C" bool CNC_File_Available(char const * filename);

class CCFileClass {
	public:
		CCFileClass(char const * filename) { Name = filename; }
		bool Is_Available(void) const { return CNC_File_Available(Name); }

		char const * Name;
};

inline void _makepath(char * path, char const *, char const *,
	char const * fname, char const * ext)
{
	char * out = path;
	while (*fname) {
		*out++ = *fname++;
	}
	while (*ext) {
		*out++ = *ext++;
	}
	*out = '\0';
}

inline int stricmp(char const * first, char const * second)
{
	while (*first && *second) {
		int a = (unsigned char)*first++;
		int b = (unsigned char)*second++;
		if (a >= 'A' && a <= 'Z') a += 'a' - 'A';
		if (b >= 'A' && b <= 'Z') b += 'a' - 'A';
		if (a != b) {
			return a - b;
		}
	}
	return (unsigned char)*first - (unsigned char)*second;
}

inline char const * CNC_strstr(char const * text, char const * sub)
{
	if (*sub == '\0') {
		return text;
	}
	while (*text) {
		char const * a = text;
		char const * b = sub;
		while (*a && *b && *a == *b) {
			a++;
			b++;
		}
		if (*b == '\0') {
			return text;
		}
		text++;
	}
	return 0;
}

#define strstr CNC_strstr

inline char const * Text_String(int string)
{
	static char buffer[32];
	char * out = buffer;
	int value = string;
	if (value < 0) {
		*out++ = '-';
		value = -value;
	}
	char digits[12];
	int count = 0;
	if (value == 0) {
		digits[count++] = '0';
	}
	while (value) {
		digits[count++] = (char)('0' + value % 10);
		value /= 10;
	}
	while (count) {
		*out++ = digits[--count];
	}
	*out = '\0';
	return buffer;
}

inline int CNC_Random_Pick(int low, int high)
{
	static unsigned seed = 12345u;
	seed = seed * 1103515245u + 12345u;
	unsigned span = (unsigned)(high - low + 1);
	return low + (int)((seed >> 16) % span);
}

template<class T> inline T Sim_Random_Pick(T a, T b)
{
	return (T)CNC_Random_Pick((int)a, (int)b);
}

#endif
