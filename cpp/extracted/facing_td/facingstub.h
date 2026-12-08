// The closure `facing.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/FACING.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the
// shipped file, the unit's live lines reach `DirType`, `Facing32`, `MIN`, `ABS`
// and `NoInitClass` plus `Facing_To_32`. Every one of them is spelled here, and
// five of the six come from headers that *are* in the tree:
//
//   * `DirType` and its four arithmetic operators are `DEFINES.H`'s, verbatim --
//     the Tiberian Dawn spelling has `DIR_MAX=254` and the harvester specials
//     `DIR_SW_X1` / `DIR_SW_X2`, unlike the Red Alert one.
//   * `Facing32[256]` is `CONST.CPP`'s live table, verbatim -- the one under the
//     "3D-Studio compensating factor" comment, not the one inside
//     `#ifdef OBSOLETE`.
//   * `MIN` is `DEFINES.H`'s macro (case-sensitive: upper-case), verbatim.
//   * `Facing_To_32` is `FUNCTION.H`'s one-liner `inline int Facing_To_32(DirType
//     facing) {return Facing32[facing];}`, verbatim.
//   * `NoInitClass` is `FTIMER.H`'s, verbatim.
//
// **`ABS` is the one name with no shipped source in the tree.** It is not defined
// in any header, any `.CPP`, any makefile or any project file; it reaches this
// translation unit only through `<wwlib32.h>`, the vendor library that is not in
// the tree and not on disk. So it is spelled here as the two-line macro its one
// use site has to mean, and that spelling is a *deviation*: both halves of the
// differential harness compile it, so what the comparison proves is
// `FacingClass`'s own logic -- the branch structure of `Rotation_Adjust`, the
// clamp, the difference arithmetic, the table lookup -- against a shared helper.
// It does not prove the helper, because there is no shipped helper to prove it
// against. That is recorded in the disposition table rather than left implicit.
//
// **Constant sweep warning (from the plan):** the twin's constants must NOT be
// assumed from the RA crate. The TD `DirType` enum differs at `DIR_MAX` (254 vs
// 255) and has two extra enumerators (`DIR_SW_X1`, `DIR_SW_X2`). The
// `patch_facing_td_output.py` post-pass asserts the shipped values and fails on
// a disagreement. The facing rounding at every ratio, the eight compass values,
// and the diagonals are the sweep.
#ifndef FACINGSTUB_H
#define FACINGSTUB_H

/* `NoInitClass`, from `FTIMER.H`. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `DirType` and its operators, from `DEFINES.H` -- the Tiberian Dawn spelling. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,		// Direction of harvester while unloading.
	DIR_SW_X2=(5<<5)-16,	// Direction of harvester while unloading.
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

inline DirType operator + (DirType f1, DirType f2) { return (DirType)(((int)f1 + (int)f2) & 0x00FF); }
inline DirType operator + (DirType f1, int f2) { return (DirType)(((int)f1 + (int)f2) & 0x00FF); }
inline DirType operator - (DirType f1, DirType f2) { return (DirType)(((int)f1 - (int)f2) & 0x00FF); }
inline DirType operator - (DirType f1, int f2) { return (DirType)(((int)f1 - (int)f2) & 0x00FF); }

/* `MIN`, from `DEFINES.H` (case-sensitive: upper-case). */
#define MIN(x, y) (((x) < (y)) ? (x) : (y))

/* `ABS` -- the one deviation. See the preamble. */
#define ABS(x) (((x) < 0) ? -(x) : (x))

/* `Facing32`, `CONST.CPP`'s live table. `Facing_To_32` is `FUNCTION.H`'s one-liner. */
extern unsigned char const Facing32[256];
inline int Facing_To_32(DirType facing) { return Facing32[facing]; }

#endif