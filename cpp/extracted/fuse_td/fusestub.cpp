// `Distance(COORDINATE, COORDINATE)`, from `COORD.CPP`'s live body.
//
// The Tiberian Dawn `FUNCTION.H` spells the same algorithm as the `#ifdef NEVER`
// fallback around `Distance_Coord`, whose `#pragma aux` inline assembly does not
// parse on this host. This is that fallback, verbatim, with the coordinate
// helpers from the same header.
#include "fusestub.h"

int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int	diff1, diff2;

	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + ((unsigned)diff2 / 2));
	}
	return(diff2 + ((unsigned)diff1 / 2));
}
