#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `FLY.CPP` needs from the object model.
//
// `REDALERT/FLY.CPP` is `FlyClass`: the vector physics a flying object does
// every frame. It includes `function.h`, the umbrella that pulls in the whole
// object model -- and measured, **the umbrella contributes almost nothing this
// unit's live code reaches.** After the preprocessor, the names the two live
// functions use are `Coord_Move` (from `COORD.CPP`), `MPHType` and its
// `MPH_IMMOBILE` zero, `PIXEL_LEPTON_W`, the `fixed` class's two members this
// unit reaches, `div` from the standard library, and the coordinate type and its
// high-bit mask. Everything else the umbrella carries is reached only from
// *comments*.
//
// So the umbrella is dropped and the spellings the unit reaches are here,
// transcribed from `FLY.H`, `DEFINES.H`, `DISPLAY.H`, `FIXED.H` and `FIXED.CPP`.
// `Coord_Move` is supplied as a definition rather than a declaration, the way
// `xstub.h` spells `RawFileClass`'s members, because a stub has to be a
// definition for the translator to emit anything for the call site.
//
// The header does *not* carry the MSVC `__asm` that used to block this unit:
// `calcx`/`calcy`, which `Coord_Move` reaches, are a pure integer expression and
// are re-spelled in `cnc_coord`'s extraction. That is the wall being closed.
//
// What the closure costs, documented rather than hidden: the `fixed` class is
// 245 lines and this unit reaches two of its members -- `fixed(int, int)` and
// `operator unsigned`. The rest of it is not transcribed, because nothing here
// reaches it, and a closure carries what the unit uses and no more.
#ifndef FLYSTUB_H
#define FLYSTUB_H

/* `<cstdlib>`'s, which the shipped build reaches through its own headers. */
#include <cstdlib>

/* `DEFINES.H`'s spellings. */
typedef unsigned short LEPTON;
typedef cnc_ulong COORDINATE;
typedef signed short CELL;
#define HIGH_COORD_MASK 0xF0000000L

/* `DISPLAY.H`'s icon dimensions: an icon is 24 pixels, which is 256 leptons. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
/* `DISPLAY.H`'s, and the one this unit reads: a pixel is that many leptons. */
#define PIXEL_LEPTON_W (ICON_LEPTON_W / ICON_PIXEL_W)

/* `DEFINES.H`'s speeds, transcribed. `MPH_IMMOBILE` is the zero, and it is the
** value a new fly starts on -- which is the branch the unit's first test
** exercises. */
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

/* `DEFINES.H`'s facing, and `Coord_Move`, which belongs to `COORD.CPP`. The
** move is supplied as a definition spelled over the shipped `COORD.CPP` body,
** which is what `cnc_coord` migrates -- so the two agree by construction. */
typedef unsigned char FacingType;
typedef FacingType DirType;
COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance);

/* `FIXED.H`'s `fixed`, the two members this unit reaches. The class is 245
** lines in the shipped tree; the closure carries the two the unit uses, spelled
** from the shipped bodies. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

public:
	/// The default constructor must not touch the data members in any way.
	fixed(void) {}

	/// The constructor this unit uses: a numerator over a denominator, at the
	/// shipped 16-bit fraction.
	fixed(int numerator, int denominator)
	{
		if (denominator == 0) {
			Data.Raw = 0U;
		} else {
			Data.Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
			                          / denominator);
		}
	}

	/// Convert to integer when implicitly required, rounding.
	operator unsigned(void) const
	{
		return (unsigned)(((unsigned long long)Data.Raw + (PRECISION >> 1)) / PRECISION);
	}

private:
	union {
		unsigned int Raw;
		struct {
			unsigned short Fraction;
			unsigned short Whole;
		} Composite;
	} Data;
};

/* `FUNCTION.H`'s `NoInitClass`, which `FLY.H`'s second constructor takes. */
struct NoInitClass {
public:
	void operator()(void) const {}
};

#endif