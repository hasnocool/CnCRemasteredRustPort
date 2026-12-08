// The closure `facing.cpp` needs from the object model.
//
// `REDALERT/FACING.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model -- the blocker behind 168 unmigrated Red Alert files. But
// measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the
// unit is 40 live lines whose only external names are `DirType`, `Facing32`,
// `min`, `ABS` and `NoInitClass`. Every one of them is spelled here, and four of
// the five come from headers that *are* in the tree:
//
//   * `DirType` and its four arithmetic operators are `FACE.H`'s, verbatim.
//   * `Facing32[256]` is `CONST.CPP`'s live table, verbatim -- the one under the
//     "3D-Studio compensating factor" comment, not the one inside
//     `#ifdef OBSOLETE`.
//   * `min` is `JSHELL.H`'s `template<class T> inline T min`, verbatim. The
//     header itself cannot be included, because it reaches `<windows.h>`
//     through `key.h`.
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
#ifndef FACINGSTUB_H
#define FACINGSTUB_H

/* `NoInitClass`, from `FTIMER.H`. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `DirType` and its operators, from `FACE.H`. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;

inline DirType operator + (DirType f1, DirType f2) { return (DirType)(((int)f1 + (int)f2) & 0x00FF); }
inline DirType operator + (DirType f1, int f2) { return (DirType)(((int)f1 + (int)f2) & 0x00FF); }
inline DirType operator - (DirType f1, DirType f2) { return (DirType)(((int)f1 - (int)f2) & 0x00FF); }
inline DirType operator - (DirType f1, int f2) { return (DirType)(((int)f1 - (int)f2) & 0x00FF); }

/* `min`, from `JSHELL.H`. */
template<class T> inline T min(T value1, T value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

/* `ABS` -- the one deviation. See the preamble. */
#define ABS(x) (((x) < 0) ? -(x) : (x))

/* `Facing32`, `CONST.CPP`'s live table. `Dir_To_32` is `INLINE.H`'s one-liner. */
extern unsigned char const Facing32[256];
inline int Dir_To_32(DirType facing) { return Facing32[facing]; }

#endif
