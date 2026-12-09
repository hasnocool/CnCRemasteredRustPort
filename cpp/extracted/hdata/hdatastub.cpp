// The state and CRT half of the `hdata` closure.
//
//   * `ColorRemaps` -- the shipped table is filled by `GLOBALS.CPP` from the
//     palette; the unit only stores the address of the selected `RemapTable`,
//     so eleven distinct deterministic tables stand in for it. The harness
//     compares the bytes and the per-colour identity.
//   * `HouseTypes` -- the fixed heap `INIT.CPP` sizes with
//     `Set_Heap(HOUSE_COUNT)`; the bounded storage is in `hdatastub.h`.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "hdata.h"

#include <ctype.h>

static unsigned char const RemapMarker0[256] = {1};
static unsigned char const RemapMarker1[256] = {2};
static unsigned char const RemapMarker2[256] = {3};
static unsigned char const RemapMarker3[256] = {4};
static unsigned char const RemapMarker4[256] = {5};
static unsigned char const RemapMarker5[256] = {6};
static unsigned char const RemapMarker6[256] = {7};
static unsigned char const RemapMarker7[256] = {8};
static unsigned char const RemapMarker8[256] = {9};
static unsigned char const RemapMarker9[256] = {10};
static unsigned char const RemapMarker10[256] = {11};

RemapControlType ColorRemaps[PCOLOR_COUNT] = {
	{0, 0, RemapMarker0},
	{0, 1, RemapMarker1},
	{0, 2, RemapMarker2},
	{0, 3, RemapMarker3},
	{0, 4, RemapMarker4},
	{0, 5, RemapMarker5},
	{0, 6, RemapMarker6},
	{0, 7, RemapMarker7},
	{0, 8, RemapMarker8},
	{0, 9, RemapMarker9},
	{0, 10, RemapMarker10},
};

TFixedIHeapClass HouseTypes;

int stricmp(char const *a, char const *b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++;
		b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}
