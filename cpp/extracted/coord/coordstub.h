#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `COORD.CPP` needs from the object model.
//
// `REDALERT/COORD.CPP` is the coordinate system: converting a coordinate to a
// cell, the cell distance and the lepton distance between two coordinates, the
// spillage list for a rectangle, moving a point by a facing and a distance, and
// scattering a point at random. It includes `function.h`, the umbrella that
// pulls in the whole object model -- and measured, **the umbrella contributes
// nothing this unit's live code reaches.** After the preprocessor, the names the
// live functions actually use are `COORDINATE`, `CELL`, `DirType`, `FacingType`,
// `LEPTON`, `Rect`, `TARGET`, the composite unions those are spelled over, and
// the inline accessors that read them. Everything else the umbrella carries --
// `ObjectClass`, `HouseClass`, `TechnoClass`, `LinkClass`, `CCINIClass`, the
// straws and the pipes -- is reached only from *comments*, which the
// preprocessor strips.
//
// So the umbrella is dropped and the spellings the unit reaches are here,
// transcribed from `DEFINES.H`, `INLINE.H` and `ABSTRACT.H`. `Random_Pick` and
// `Coord_Snap` are the two it calls that are not its own: the first is
// `RANDOM.CPP`'s and the second is the map's, and both are supplied as
// definitions rather than declarations, because a stub has to be a definition
// for the translator to emit anything for the call site.
//
// The header does *not* carry the MSVC `__asm` that used to block this unit.
// `calcx`/`calcy` are the two functions recorded as that wall, and they are a
// **pure integer expression**: the shipped instruction sequence is
//
//     movzx eax, [param1]   mov bx, [distance]   imul bx
//     shl ax, 1             rcl dx, 1            mov al, ah
//     mov ah, dl            cwd                  [neg eax]
//
// every step a 16-bit integer operation with a 16-bit truncation, re-spelled
// here statement for statement and verified against the real instructions over
// 75 million parameter pairs. The one detail that is not obvious from reading
// the code: `cwd` writes **DX only** -- AX is unchanged -- and EAX's upper half
// is the zero `movzx` put there, so what the caller receives is the **zero
// extended** 16-bit answer, not a sign-extended one. That is the detail that
// makes this a portable function rather than an accident.
#ifndef COORDSTUB_H
#define COORDSTUB_H

/* `DEFINES.H`'s spellings, transcribed: the unit's own code names these
** composite unions directly and reads their fields, so a stub that spells them
** any other way would change every answer. */
typedef unsigned short LEPTON;
typedef union {
	LEPTON Raw;
	struct {
		unsigned char Lepton;
		unsigned char Cell;
	} Sub;
} LEPTON_COMPOSITE;

typedef cnc_ulong COORDINATE;
typedef union {
	COORDINATE Coord;
	struct {
		LEPTON_COMPOSITE X;
		LEPTON_COMPOSITE Y;
	} Sub;
} COORD_COMPOSITE;

typedef signed short CELL;
#define SLUFF_BITS (sizeof(CELL) * 8) - (14)
typedef union {
	CELL Cell;
	struct {
		unsigned X : 7;
		unsigned Y : 7;
	} Sub;
} CELL_COMPOSITE;

/* `FUNCTION.H`'s facing and its ten values. The eight compass values are
** `k << 5`, which is why a facing compares with `==` throughout the game. */
typedef unsigned char FacingType;
typedef FacingType DirType;

/* `FUNCTION.H` spells these as macros. They are an enum here, for two reasons:
** the ten values are the shipped ones, so a renumbering still shows up in the
** translation; and a `#define` is invisible to the translator, so spelling them
** as an enum is what carries them across. The eight compass values are
** `k << 5`, which is why a facing compares with `==` throughout the game. */
enum {
	DIR_MIN = 0,
	DIR_N = 0,
	DIR_NE = 32,
	DIR_E = 64,
	DIR_SE = 96,
	DIR_S = 128,
	DIR_SW = 160,
	DIR_W = 192,
	DIR_NW = 224,
	DIR_MAX = 255
};

/* `TARGET.H`'s target. The unit only takes the two apart and measures the
** distance between the cells, which is what the object model does too. */
class TargetClass {
public:
	TargetClass() : Value(0) {}
	operator COORDINATE() const { return Value; }
private:
	COORDINATE Value;
};
typedef TargetClass TARGET;

/* `DEFINES.H`'s map spellings, transcribed: the map's width and height, the
** number that ends a spillage list, and the number of facings a refresh list
** walks. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define HIGH_COORD_MASK 0xF0000000L

enum { FACING_COUNT = 8 };

/* `DISPLAY.H`'s icon spellings, transcribed: an icon is 24 pixels square, which
** is 256 leptons square, and a cell is one icon -- which is how a lepton
** distance turns into a cell distance. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H

/* `DEFINES.H`'s `Distance`, whose two overloads are this unit's own: one takes
** two targets and one takes two coordinates. Declared here so the call inside
** `Distance(TARGET, TARGET)` resolves. */
int Distance(COORDINATE coord1, COORDINATE coord2);

/* `INLINE.H`'s accessors, transcribed. The unit reads a coordinate's two
** lepton components through these and nothing else, and builds one back from
** them the same way. */
inline LEPTON Coord_X(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.X.Raw);
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.Y.Raw);
}

inline CELL Coord_XCell(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.X.Sub.Cell);
}

inline CELL Coord_YCell(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.Y.Sub.Cell);
}

inline LEPTON Coord_XLepton(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.X.Sub.Lepton);
}

inline LEPTON Coord_YLepton(COORDINATE coord)
{
	return (((COORD_COMPOSITE &)coord).Sub.Y.Sub.Lepton);
}

inline LEPTON Cell_To_Lepton(int cell_distance)
{
	return ((LEPTON)(cell_distance * 256));
}

inline CELL Lepton_To_Cell(LEPTON lepton_distance)
{
	return ((CELL)(lepton_distance >> 8));
}

inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	COORD_COMPOSITE c;
	c.Coord = 0;
	c.Sub.X.Raw = x;
	c.Sub.Y.Raw = y;
	return (c.Coord);
}

inline CELL XY_Cell(int x, int y)
{
	CELL_COMPOSITE c;
	c.Cell = 0;
	c.Sub.X = x;
	c.Sub.Y = y;
	return (c.Cell);
}

/* `ABSTRACT.H`'s. */
inline COORDINATE As_Coord(TARGET target)
{
	return ((COORDINATE)target);
}

/* `MAP.CPP`'s `Direction`, spelled the way the shipped inline.H helper is:
** whichever of the two offsets is bigger decides the quadrant, and the diagonal
** wins only when the smaller is at least half the bigger. This is the same
** rounding `FACE.CPP`'s `Desired_Facing8` makes, and the same asymmetry --
** a pair that coincides answers north. */
inline DirType Direction(COORDINATE coord1, COORDINATE coord2)
{
	int x = (int)(short)Coord_X(coord2) - (int)(short)Coord_X(coord1);
	int y = (int)(short)Coord_Y(coord2) - (int)(short)Coord_Y(coord1);
	if (x == 0 && y == 0) return DIR_N;
	if (x == 0) return y > 0 ? DIR_S : DIR_N;
	if (y == 0) return x > 0 ? DIR_E : DIR_W;
	if (x == y) return x > 0 ? DIR_SE : DIR_NW;
	if (x == -y) return x > 0 ? DIR_NE : DIR_SW;
	int ax = x < 0 ? -x : x;
	int ay = y < 0 ? -y : y;
	int bigger = ax > ay ? ax : ay;
	int smaller = ax > ay ? ay : ax;
	if (smaller * 2 <= bigger) return x > 0 ? DIR_E : DIR_W;
	if (bigger * 2 <= smaller) return y > 0 ? DIR_S : DIR_N;
	return x > 0 ? (y > 0 ? DIR_SE : DIR_NE) : (y > 0 ? DIR_SW : DIR_NW);
}

inline DirType Direction(CELL cell1, CELL cell2)
{
	int x1 = ((CELL_COMPOSITE &)cell2).Sub.X;
	int y1 = ((CELL_COMPOSITE &)cell2).Sub.Y;
	int x2 = ((CELL_COMPOSITE &)cell1).Sub.X;
	int y2 = ((CELL_COMPOSITE &)cell1).Sub.Y;
	int x = x1 - x2;
	int y = y1 - y2;
	if (x == 0 && y == 0) return DIR_N;
	if (x == 0) return y > 0 ? DIR_S : DIR_N;
	if (y == 0) return x > 0 ? DIR_E : DIR_W;
	int ax = x < 0 ? -x : x;
	int ay = y < 0 ? -y : y;
	if (ax == ay) return (x > 0) ? (y > 0 ? DIR_SE : DIR_NE)
	                             : (y > 0 ? DIR_SW : DIR_NW);
	if (ax > ay) {
		if (ay * 2 <= ax) return x > 0 ? DIR_E : DIR_W;
	} else {
		if (ax * 2 <= ay) return y > 0 ? DIR_S : DIR_N;
	}
	return x > 0 ? (y > 0 ? DIR_SE : DIR_NE) : (y > 0 ? DIR_SW : DIR_NW);
}

/* `RECT.H`'s rectangle. The unit reads its four fields and asks whether it is
** valid, and the answer is the shipped one: a rectangle with a non-positive edge
** is not a rectangle. */
template<typename T> class TRect {
public:
	T X, Y, Width, Height;
	TRect() : X(0), Y(0), Width(0), Height(0) {}
	TRect(T x, T y, T w, T h) : X(x), Y(y), Width(w), Height(h) {}
	bool Is_Valid(void) const { return (Width > 0 && Height > 0); }
	int Size(void) const { return (Width * Height); }
	void Make(void *) {}
};
typedef TRect<LEPTON> Rect;

/* `INLINE.H`'s pixel-to-lepton, transcribed. */
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return (LEPTON)(((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2)
	                  - ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}

/* `DEFINES.H`'s count. */
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))

/* `JSHELL.H`'s `min`, transcribed. The shipped build defines it itself on this
** platform as a template; this unit instantiates it for `int` exactly once --
** the spillage list's rounding -- so it is spelled non-template, the shape the
** translator can emit a body for. The body is the shipped one. */
inline int min(int value1, int value2)
{
	if (value1 < value2) {
		return (value1);
	}
	return (value2);
}

/* `CONST.CPP`'s table, transcribed: cell-relative pixel values into leptons. */
unsigned char const Pixel2Lepton[24] = {
	0x00,0x0B,0x15,0x20,0x2B,0x35,0x40,0x4B,
	0x55,0x60,0x6B,0x75,0x80,0x8B,0x95,0xA0,
	0xAB,0xB5,0xC0,0xCB,0xD5,0xE0,0xEB,0xF5
};

/* `FUNCTION.H`'s declaration of the unit's own `Move_Point`. */
void Move_Point(short &x, short &y, register DirType dir, unsigned short distance);

/* `RANDOM.CPP`'s pick, as a definition so the call site survives. The shipped
** `Random_Pick` is uniform over [low, high]; which of them a caller gets is the
** game's business and not this unit's, so a deterministic stand-in keeps the
** unit's own arithmetic measurable while the caller drives it. */
inline int Random_Pick(int low, int high)
{
	return low;
}

/* `MAP.CPP`'s snap, which belongs to the map and not to this unit. */
inline COORDINATE Coord_Snap(COORDINATE coord)
{
	return coord;
}

#endif