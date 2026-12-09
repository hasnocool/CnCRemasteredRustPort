// The closure `FLY.CPP` needs from the object model -- the Tiberian Dawn twin.
//
// `TIBERIANDAWN/FLY.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured, the umbrella contributes nothing this unit's two
// live functions reach. What they do reach is:
//
//   * `Physics`: `COORDINATE`, `DirType`, `MPHType`/`MPH_IMMOBILE`, `PIXEL_LEPTON_W`,
//     `div` from `<cstdlib>`, `Coord_Move` (from `COORD.CPP`), and the literal
//     `0xC000C000L` the shipped code masks the new coordinate with. That literal
//     is the Tiberian Dawn spelling: the Red Alert copy reaches
//     `HIGH_COORD_MASK` (0xF0000000) instead, and the two masks are **not** the
//     same -- TD's catches the top two bits of *each* 16-bit component, RA's the
//     top nibble of the whole word. The literal is transcribed, not assumed.
//   * `Fly_Speed`: `Fixed_To_Cardinal`, which is the Tiberian Dawn throttle. The
//     Red Alert copy uses `maximum * fixed(speed, 256)` instead, and the two
//     disagree by more than a rounding: TD's is proportional
//     (`base * fixed / 256`), RA's quantizes to whole ceilings. This is the
//     constant/behaviour hazard the plan names, and the post-pass pins TD's.
//
// So the umbrella is dropped and the spellings the unit reaches are here,
// transcribed from `DEFINES.H`, `DISPLAY.H` and the shipped `FLY.H`. The two
// helpers whose bodies live in other units are declared here and defined in
// `flystub.cpp`, which is the second translation unit:
//
//   * `Coord_Move` belongs to `COORD.CPP`, already migrated as `cnc_coord`; its
//     definition routes there so the body exists exactly once.
//   * `Fixed_To_Cardinal` belongs to `MiscAsm.cpp`, whose shipped body is 32-bit
//     MSVC inline assembly. It is spelled in `flystub.cpp` statement for
//     statement from that assembly (the `mul`/`add 0x80`/`shr 8` sequence and
//     the `0xFF000000` clamp), because the assembly itself is not compilable on
//     this target. That spelling is the same one the Rust post-pass carries, and
//     the differential harness cannot prove it -- there is no shipped C body to
//     prove it against -- so it is documented as a shared helper, the way
//     `facing_td` documents `ABS`.
//
// Win32 widths are pinned: the shipped `COORDINATE` is `unsigned long`, which is
// four bytes on the game's Windows build and eight on this host, so it is
// `unsigned int` here -- the width `cnc_coord` carries.
#ifndef FLYSTUB_H
#define FLYSTUB_H

/* `<cstdlib>`'s `div`, which the shipped build reaches through its own headers. */
#include <cstdlib>

/* `DEFINES.H`'s spellings, with the Win32 widths pinned. */
typedef unsigned short LEPTON;
typedef unsigned int COORDINATE;		/* shipped unsigned long, four bytes on Win32 */
typedef signed short CELL;
typedef unsigned char FacingType;
typedef FacingType DirType;

/* `DISPLAY.H`'s icon dimensions: an icon is 24 pixels, which is 256 leptons. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
/* `DISPLAY.H`'s, and the one this unit reads: a pixel is that many leptons.
** The macro is integer division, so 256/24 truncates to 10 -- it is not 256. */
#define PIXEL_LEPTON_W (ICON_LEPTON_W / ICON_PIXEL_W)

/* `DEFINES.H`'s speeds, transcribed. `MPH_IMMOBILE` is the zero a new fly starts
** on, which is the branch `Physics` tests first. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE = 0,
	MPH_VERY_SLOW = 5,
	MPH_KINDA_SLOW = 6,
	MPH_SLOW = 8,
	MPH_SLOW_ISH = 10,
	MPH_MEDIUM_SLOW = 12,
	MPH_MEDIUM = 18,
	MPH_MEDIUM_FAST = 30,
	MPH_MEDIUM_FASTER = 35,
	MPH_FAST = 40,
	MPH_ROCKET = 60,
	MPH_VERY_FAST = 100,
	MPH_LIGHT_SPEED = 255
} MPHType;

/* `COORD.CPP`'s, supplied as a declaration here and routed onto `cnc_coord` by
** the definition in `flystub.cpp`: the arithmetic exists once. */
COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance);

/* `MiscAsm.cpp`'s throttle, whose shipped body is inline assembly; the
** definition in `flystub.cpp` spells it. */
unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed);

#endif
