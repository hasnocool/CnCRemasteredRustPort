// The closure `REDALERT/THEME.CPP` needs from the object model.
//
// `THEME.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. The unit itself is `ThemeClass`: the score table, the
// constructor, `AI`, `Base_Name`, `From_Name`, `Full_Name`, `Is_Allowed`,
// `Next_Song`, `Play_Song`, `Queue_Song`, `Scan`, `Set_Theme_Data`, `Stop`,
// `Suspend`, `Still_Playing`, `Theme_File_Name` and `Track_Length`.
//
// What the closure supplies:
//
//   * `ThemeType` (`DEFINES.H:862-912`) with the shipped enumerator order, so
//     `THEME_COUNT` is 34 without `FIXIT_CSII` and `THEME_QUIET`/`THEME_NONE`
//     are -3/-1.
//   * the `TXT_THEME_*` text ids (`CONQUER.H:451-533`), and the house bit
//     flags (`DEFINES.H:1160-1206`) the score table stores.
//   * `CCFileClass::Is_Available` as a recorder: the unit only asks whether a
//     score file exists, so the harness scripts the answer.
//   * `_makepath` as the shipped two-component construction (`fname` + `ext`);
//     the drive/directory arguments are always NULL at this call site.
//   * `Text_String` as a deterministic text table (`"text <id>"`), `stricmp`
//     as the MSVC case-insensitive compare, `strstr` as a substring scan, and
//     `Sim_Random_Pick` as a self-contained LCG so the shuffle loop is
//     reproducible on both sides without the game RNG.
//   * the audio surface (`File_Stream_Sample_Vol`, `Sound_Callback`,
//     `Stop_Sample`, `Sample_Status`, `Fade_Sample`) and the option/state
//     globals (`Options`, `ScoresPresent`, `SampleType`, `Debug_Quiet`); the
//     harness records and scripts them.
//   * the solo-play state `Is_Allowed` reads: `PlayerPtr->ActLike`,
//     `Session.Type`, `Scen.Scenario` and `GAME_NORMAL`.
//
// Shipped values pinned here: `TIMER_SECOND` 60 (`DEFINES.H:3116`),
// `_MAX_FNAME`/`_MAX_EXT` 256 (MSVC `stdlib.h`), `THEME_COUNT` 34 and
// `THEME_LAST` 33.
#ifndef THEMESTUB_H
#define THEMESTUB_H

#include <stddef.h>
#include <string.h>

// MSVC `stdlib.h`'s path component limits.
#ifndef _MAX_FNAME
#define _MAX_FNAME 256
#endif
#ifndef _MAX_EXT
#define _MAX_EXT 256
#endif

// `DEFINES.H:3116`.
#define TIMER_SECOND 60

// `DEFINES.H:862-912`, without `FIXIT_CSII`: 34 scores, `THEME_LAST` 33.
typedef enum ThemeType : char {
	THEME_QUIET = -3,
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_BIGF,
	THEME_CRUS,
	THEME_FAC1,
	THEME_FAC2,
	THEME_HELL,
	THEME_RUN1,
	THEME_SMSH,
	THEME_TREN,
	THEME_WORK,
	THEME_AWAIT,
	THEME_DENSE_R,
	THEME_FOGGER1A,
	THEME_MUD1A,
	THEME_RADIO2,
	THEME_ROLLOUT,
	THEME_SNAKE,
	THEME_TERMINAT,
	THEME_TWIN,
	THEME_VECTOR1A,

	THEME_MAP,
	THEME_SCORE,
	THEME_INTRO,
	THEME_CREDITS,

	THEME_2ND_HAND,
	THEME_ARAZOID,
	THEME_BACKSTAB,
	THEME_CHAOS2,
	THEME_SHUT_IT,
	THEME_TWINMIX1,
	THEME_UNDER3,
	THEME_VR2,

	THEME_COUNT,
	THEME_LAST = (int)THEME_COUNT - 1,
	THEME_FIRST = 0
} ThemeType;

// The shipped source increments `ThemeType` (`THEME.CPP:256,538,549,579`);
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

// `DEFINES.H:1160-1181`.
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

// `DEFINES.H:1196-1206`.
#define HOUSEF_ENGLAND (1L << HOUSE_ENGLAND)
#define HOUSEF_SPAIN   (1L << HOUSE_SPAIN)
#define HOUSEF_GREECE  (1L << HOUSE_GREECE)
#define HOUSEF_USSR    (1L << HOUSE_USSR)
#define HOUSEF_UKRAINE (1L << HOUSE_UKRAINE)
#define HOUSEF_GERMANY (1L << HOUSE_GERMANY)
#define HOUSEF_FRANCE  (1L << HOUSE_FRANCE)
#define HOUSEF_TURKEY  (1L << HOUSE_TURKEY)
#define HOUSEF_GOOD    (1L << HOUSE_GOOD)
#define HOUSEF_BAD     (1L << HOUSE_BAD)
#define HOUSEF_ALLIES  (HOUSEF_ENGLAND | HOUSEF_SPAIN | HOUSEF_GREECE | HOUSEF_GERMANY | HOUSEF_FRANCE | HOUSEF_TURKEY | HOUSEF_GOOD)
#define HOUSEF_SOVIET  (HOUSEF_USSR | HOUSEF_UKRAINE | HOUSEF_BAD)
#define HOUSEF_NONE    0

// `CONQUER.H:451-533`.
#define TXT_THEME_BIGF      435
#define TXT_THEME_CRUS      436
#define TXT_THEME_FAC1      437
#define TXT_THEME_FAC2      438
#define TXT_THEME_HELL      439
#define TXT_THEME_RUN1      440
#define TXT_THEME_SMSH      441
#define TXT_THEME_TREN      442
#define TXT_THEME_WORK      443
#define TXT_THEME_AWAIT     444
#define TXT_THEME_DENSE_R   445
#define TXT_THEME_MAP       446
#define TXT_THEME_FOGGER1A  447
#define TXT_THEME_MUD1A     448
#define TXT_THEME_RADIO2    449
#define TXT_THEME_ROLLOUT   450
#define TXT_THEME_SNAKE     451
#define TXT_THEME_TERMINAT  452
#define TXT_THEME_TWIN      453
#define TXT_THEME_VECTOR1A  454
#define TXT_THEME_INTRO     475
#define TXT_THEME_SCORE     478
#define TXT_THEME_CREDITS   512
#define TXT_THEME_2ND_HAND  526
#define TXT_THEME_ARAZOID   527
#define TXT_THEME_BACKSTAB  528
#define TXT_THEME_CHAOS2    529
#define TXT_THEME_SHUT_IT   530
#define TXT_THEME_TWINMIX1  531
#define TXT_THEME_UNDER3    532
#define TXT_THEME_VR2       533

// `SESSION.H`'s game type the solo-play check compares.
#define GAME_NORMAL 0

// `OPTIONS.H:61-95`, narrowed to the members the theme engine reads. The
// shipped `ScoreVolume` is `fixed`; only its equality to zero matters here.
class GameOptionsClass {
	public:
		int ScoreVolume;
		unsigned IsScoreRepeat : 1;
		unsigned IsScoreShuffle : 1;
};

extern GameOptionsClass Options;
extern bool ScoresPresent;
extern int SampleType;
extern bool Debug_Quiet;

// `FUNCTION.H`'s solo-play state.
class HouseClass {
	public:
		HousesType ActLike;
};

extern HouseClass * PlayerPtr;

class SessionClass {
	public:
		int Type;
};

extern SessionClass Session;

class ScenarioClass {
	public:
		int Scenario;
};

extern ScenarioClass Scen;

// `AUDIO.H`'s streaming surface, declarations only. The harness records them.
int File_Stream_Sample_Vol(char const * filename, int volume, bool real_time_start = false);
void Sound_Callback(void);
void Stop_Sample(int handle);
int Sample_Status(int handle);
void Fade_Sample(int handle, int ticks);

// `CCFILE.H`: only the availability question this unit asks.
extern "C" bool CNC_File_Available(char const * filename);

class CCFileClass {
	public:
		CCFileClass(char const * filename) { Name = filename; }
		bool Is_Available(void) const { return CNC_File_Available(Name); }

		char const * Name;
};

// `_makepath` for the `drive=NULL, dir=NULL` call shape.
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

// MSVC CRT's case-insensitive `char` compare.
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

// `strstr`, substring scan (the CRT name is aliased because glibc declares
// its own `noexcept` one).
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

// `Text_String` (`INLINE.H:921-930`) as a deterministic "text <id>" table: the
// unit only uses the returned pointer as an opaque full-name string.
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

// A self-contained LCG in place of `NonCriticalRandomNumber`
// (`INLINE.H:1003-1006`), so the shuffle loop is reproducible on both sides.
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
