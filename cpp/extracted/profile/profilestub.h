// The closure `REDALERT/PROFILE.CPP` needs from the object model.
//
// The unit is the Red Alert private-profile reader/writer: it scans an
// in-memory INI buffer for a section and an entry, reads and writes integers
// and strings, and also carries the `Read_Bin_*` / `Write_Bin_*` serialisation
// helpers. It includes `function.h`, the umbrella that pulls in the whole
// object model.
//
// Measured with `tools/measure_units.py`: 388 own live lines and two class
// names. One of them, `Read_Private_Config_Struct`'s `INIClass`/`FileClass`
// pair, is the OO layer: that function is carved out of the extraction and
// stays in the C++ core (see `profile.h`). Everything else reaches no class at
// all; the names it does use are the C library it was compiled against plus the
// three MSVC/asm helpers below.
//
//   * `memicmp` / `strupr` are MSVC's `<string.h>` extensions. The shipped build
//     resolves them there; glibc has no such symbols, so the stub spells them.
//   * `strtrim` is defined in `MiscAsm.cpp` as inline assembly, which strips
//     **spaces and tabs only** from both ends of the string. That definition is
//     the one the shipped calls resolve to, so it is transcribed here rather
//     than replaced with `isspace`, which would also strip newlines and change
//     every parsed value.
#ifndef PROFILESTUB_H
#define PROFILESTUB_H

#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <strings.h>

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
 * The writers erase by `strcpy`'ing the tail over the start of the section or
 * entry being removed -- an **overlapping** copy, which the C standard leaves
 * undefined. The shipped MSVC runtime performs a forward byte copy, which is
 * what the game actually ran; glibc's vectorised `strcpy` does not, and was
 * measured corrupting the buffer in the Tiberian Dawn twin. The closure
 * therefore routes `strcpy` at a forward byte copy: the same bytes MSVC
 * produced, and portable on the harness host.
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
