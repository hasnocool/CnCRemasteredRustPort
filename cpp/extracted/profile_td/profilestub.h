// The closure `TIBERIANDAWN/PROFILE.CPP` needs from the object model.
//
// The unit is the private-profile reader/writer: it scans an in-memory INI
// buffer for a section and an entry, reads and writes integers and strings, and
// fills `NewConfigType` from the `[Sound]` / `[Language]` sections. It includes
// `function.h`, the umbrella that pulls in the whole object model -- and
// measured, the umbrella contributes **nothing** this unit's live code reaches:
// no `*Class` name appears in its own lines. The names it does use are spelled
// here from `DEFINES.H` and the C library it was compiled against.
//
// The three helpers below are not the unit's own:
//
//   * `memicmp` / `strupr` are MSVC's `<string.h>` extensions. The shipped build
//     resolves them there; glibc has no such symbols, so the stub spells them.
//   * `strtrim` is defined in `MiscAsm.cpp` as inline assembly, which strips
//     **spaces and tabs only** from both ends of the string. That definition is
//     the one the shipped calls resolve to, so it is transcribed here rather
//     than replaced with `isspace`, which would also strip newlines and change
//     every parsed value.
//
// `MAX_ENTRY_SIZE` and `NewConfigType` are `DEFINES.H`'s (lines 1956 and
// 2770-2790), transcribed field for field: the struct's order is what every
// `Read_Private_Config_Struct` assignment writes through.
#ifndef PROFILESTUB_H
#define PROFILESTUB_H

#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <strings.h>

/* `DEFINES.H:1956`. */
#define MAX_ENTRY_SIZE 15

/* `DEFINES.H:2770-2790`, the `[Sound]` / `[Language]` config block. */
typedef struct {
	unsigned DigitCard;			// SoundCardType.
	unsigned Port;					// SoundCardType.
	unsigned IRQ;					// SoundCardType.
	unsigned DMA;					// SoundCardType.
	unsigned BitsPerSample;		// bits per sound sample
	unsigned Channels;			// stereo/mono sound card
	unsigned Speed;				// stereo/mono sound card
	bool Reverse;					// Reverse left/right speakers
	char Language[4];
} NewConfigType;

/* MSVC `<string.h>`'s case-insensitive byte compare. */
static inline int memicmp(void const *a, void const *b, size_t n)
{
	return strncasecmp(static_cast<char const *>(a),
	                   static_cast<char const *>(b), n);
}

/* MSVC `<string.h>`'s in-place upper-case. */
static inline char *strupr(char *s)
{
	for (char *p = s; *p; p++)
		*p = static_cast<char>(toupper(static_cast<unsigned char>(*p)));
	return s;
}

/* `MiscAsm.cpp:1331`'s definition: strip spaces and tabs from both ends. */
static inline void strtrim(char *buffer)
{
	if (!buffer || !*buffer) {
		return;
	}
	char *src = buffer;
	while (*src == ' ' || *src == '\t') {
		src++;
	}
	char *dst = buffer;
	while (*src) {
		*dst++ = *src++;
	}
	*dst = '\0';
	while (dst > buffer && (dst[-1] == ' ' || dst[-1] == '\t')) {
		dst--;
	}
	*dst = '\0';
}

/*
 * The two writers erase by `strcpy`'ing the tail over the start of the section
 * or entry being removed -- an **overlapping** copy, which the C standard leaves
 * undefined. The shipped MSVC runtime performs a forward byte copy, which is
 * what the game actually ran; glibc's vectorised `strcpy` does not, and was
 * measured corrupting the buffer (`Channels` write turned `Reverse=0` into
 * `Reversg=0`). The closure therefore routes `strcpy` at a forward byte copy:
 * the same bytes MSVC produced, and portable on the harness host.
 */
static inline char *profile_strcpy(char *dest, char const *src)
{
	char *start = dest;
	while ((*dest++ = *src++) != '\0') {
	}
	return start;
}

#define strcpy profile_strcpy

#endif
