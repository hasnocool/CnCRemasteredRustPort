#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `COORD.CPP` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/COORD.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the
// shipped file, the unit's live lines reach `COORDINATE`, `CELL`, `DirType`,
// `FacingType`, `MIN`, `Fixed_To_Cardinal`, the four inline accessors that read
// a coordinate, `XY_Coord`, `Coord_Snap`, `Random_Pick`, `Pixel2Lepton`, the
// `MAP_CELL_*`/`REFRESH_EOL`/`ICON_*` spellings, and nothing else. The measured
// `*Class` set is empty: no `ObjectClass`, `HouseClass`, `TechnoClass`,
// `LinkClass`, `CCINIClass`, `Rect` or `TargetClass` reaches a live line. The
// Red Alert twin spells the closure over the composite unions; the Tiberian
// Dawn copy does not -- it is typed over `COORDINATE` and `CELL` and reads the
// bytes directly, which is why this stub carries no `*_COMPOSITE`.
//
// Every name is transcribed from a header that is in the tree: `DEFINES.H`
// (`COORDINATE`, `CELL`, `MAP_CELL_*`, `REFRESH_EOL`, `FacingType`, `DirType`),
// `DISPLAY.H` (`ICON_*`), `FUNCTION.H` (the accessors, `Coord_Snap` and the
// declaration of `Move_Point`) and `CONST.CPP` (`Pixel2Lepton`).
//
// Two names have no live definition in the tree, and both are spelled here from
// the source that *does* define them:
//
//   * `Fixed_To_Cardinal` is `COORDA.ASM`'s, not `COORD.CPP`'s -- the C copy in
//     the shipped file sits inside `#ifdef OBSOLETE`. Its instruction sequence
//     is `eax = base; mul fixed; add eax,0x80; test eax,0xFF000000; shr eax,8`,
//     with `0xFFFF` for an overflow, and that is what the definition below says.
//   * `MIN` is used by the shipped file at `COORD.CPP:115` but is defined
//     nowhere in the tree; it is the conventional two-argument macro, spelled
//     with the shipped argument order and semantics. Unlike `Fixed_To_Cardinal`
//     there is no shipped definition to prove it against, so both halves of the
//     harness share this spelling and the disposition records it.
//
// `Random_Pick` is `FUNCTION.H`'s macro over `IRandom`. The stub answers `low`,
// deterministically, so the unit's own arithmetic stays measurable while the
// caller drives the direction; both halves use the same stand-in.
#ifndef COORDSTUB_H
#define COORDSTUB_H

#include <stdint.h>

/* `DEFINES.H`'s coordinate types. The Win32 `unsigned long` is four bytes, and
** it is pinned to 32 bits here rather than spelled `unsigned long`, which is
** eight bytes on this host; the translation's own `u32` assertion is the other
** half of that pin. */
typedef uint32_t COORDINATE;
typedef signed short CELL;

/* `DEFINES.H`'s map controls. This is the hazard the plan names: the Tiberian
** Dawn map is 64x64 cells, not Red Alert's 128x128. */
#define MAP_CELL_MAX_X_BITS 6
#define MAP_CELL_MAX_Y_BITS 6
#define MAP_CELL_W (1 << MAP_CELL_MAX_X_BITS)
#define MAP_CELL_H (1 << MAP_CELL_MAX_Y_BITS)
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767

/* `DISPLAY.H`'s icon dimensions: a cell is 24 pixels, which is 256 leptons. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H

/* `DEFINES.H`'s cell facings, verbatim. `FACING_COUNT` is the only one the
** live code names -- as the spillage table's first dimension -- but the
** enumerators are the shipped ones, so a renumbering shows up here. */
typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,

	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

/* `DEFINES.H`'s facings, verbatim. The Tiberian Dawn spelling has `DIR_MAX=254`
** and the harvester specials, unlike Red Alert's 255-without-specials. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,
	DIR_SW_X2=(5<<5)-16,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

/* `WWSTD.H`'s word spellings, verbatim. `MAKE_LONG` returns a `long`, which is
** wider than the Win32 one on this host; every use site casts it back to
** `COORDINATE`, which is the pinned 32-bit type above. */
#define LOW_WORD(a) ((unsigned short)((cnc_long)(a) & 0x0000FFFFL))
#define HIGH_WORD(a) ((cnc_ulong)(a) >> 16)
#define MAKE_LONG(a,b) (((cnc_long)(a) << 16) | (cnc_long)((b)&0x0000FFFFL))

/* `FUNCTION.H`'s coordinate accessors, verbatim. The Tiberian Dawn spelling
** reads the packed bytes directly -- X lepton at bytes 0..1, Y at bytes 2..3. */
inline COORDINATE XY_Coord(int x, int y) {return ((COORDINATE)MAKE_LONG(y, x));}
inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}
inline CELL Coord_XLepton(COORDINATE coord) {return (CELL)(*((unsigned char*)&coord));}
inline CELL Coord_YLepton(COORDINATE coord) {return (CELL)(*(((unsigned char*)&coord)+2));}
inline COORDINATE Coord_Snap(COORDINATE coord) {return (COORDINATE)MAKE_LONG((((*(((unsigned short *)&coord)+1))&0xFF00)|0x80), (((*((unsigned short *)&coord))&0xFF00)|0x80));}

/* `FUNCTION.H`'s declaration of the unit's own `Move_Point`. */
void Move_Point(short &x, short &y, register DirType dir, unsigned short distance);

/* `COORDA.ASM`'s `Fixed_To_Cardinal`, statement for statement: 32-bit multiply
** truncated to the low half, `+ 0x80`, `0xFFFF` when the high byte is set the
** way `test eax,0FF000000h` tests it, else `>> 8`. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `CONST.CPP`'s table, verbatim: cell-relative pixel values into leptons. */
unsigned char const Pixel2Lepton[24] = {
	0x00,0x0B,0x15,0x20,0x2B,0x35,0x40,0x4B,
	0x55,0x60,0x6B,0x75,0x80,0x8B,0x95,0xA0,
	0xAB,0xB5,0xC0,0xCB,0xD5,0xE0,0xEB,0xF5
};

/* `DEFINES.H`'s two-argument minimum, which the shipped tree uses and does not
** define. See the preamble: there is no shipped definition to prove against. */
#define MIN(a,b) (((a) < (b)) ? (a) : (b))

/* `FUNCTION.H`'s `Random_Pick`, as a definition so the call site survives. The
** shipped one is a template, `Random_Picky`, over `IRandom`, uniform over
** `[low, high]`; its one use here instantiates it with `DirType`, so the
** stand-in is spelled with that type -- `DIR_N` and `DIR_MAX` are enumerators,
** and an `int` return would not convert back to the enum. It answers `low`,
** deterministically, so the unit's own arithmetic stays measurable while the
** caller drives the direction; both halves use the same stand-in. */
inline DirType Random_Pick(DirType low, DirType high)
{
	return (low);
}

#endif
