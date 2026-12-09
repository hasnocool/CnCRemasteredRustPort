// The state behind `cdatastub.h` for the Tiberian Dawn template table.
#include "cdatastub.h"

/* `CONST.CPP:282-287`, the shipped theater suffixes. */
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};

TheaterType LastTheater = THEATER_NONE;

/* The deterministic all-clear icon control map (declared reduction: the
** shipped control map is asset data). */
unsigned char const CDATA_TD_MAP[13*8] = {0};

int CdataTdCreateCalls = 0;
int CdataTdCreateType[64];
int CdataTdCreateCell[64];

/* `stricmp`'s shipped behaviour: ASCII case-insensitive compare. */
int stricmp(char const *a, char const *b)
{
	for (;;) {
		unsigned char ca = (unsigned char)*a++;
		unsigned char cb = (unsigned char)*b++;
		if (ca >= 'A' && ca <= 'Z') ca = (unsigned char)(ca + ('a' - 'A'));
		if (cb >= 'A' && cb <= 'Z') cb = (unsigned char)(cb + ('a' - 'A'));
		if (ca != cb) return (int)ca - (int)cb;
		if (ca == 0) return 0;
	}
}
