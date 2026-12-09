// The behavioural half of the `sdata_td` closure.
//
//   * `Theaters` / `LastTheater` -- the shipped theater table
//     (`CONST.CPP:282-287`) and the current-theater global (`EXTERNS.H:403`).
//   * `IsTheaterShape` / `CC_Draw_Shape` -- the draw recorder. The unit's
//     `Draw_It` gates its one draw on `Get_Image_Data()`, so the harness sets
//     `ImageData` through `Init` and compares the recorded arguments.
//   * `SmudgeClass::SmudgeClass` -- the transitory object the two creation
//     routines construct. The shipped constructor's map marking is
//     `SMUDGE.CPP`, not this unit; the recorder keeps the type and coordinate
//     the caller handed it and hands back a stable object.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "sdata.h"

#include <ctype.h>

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};

TheaterType LastTheater = THEATER_NONE;

bool IsTheaterShape = false;

int SdataDrawCalls = 0;
int SdataDrawShape[32];
int SdataDrawNum[32];
int SdataDrawX[32];
int SdataDrawY[32];
int SdataDrawWindow[32];
int SdataDrawFlags[32];
int SdataDrawTheater[32];

int SdataCreateCalls = 0;
int SdataCreateType[32];
unsigned int SdataCreateCoord[32];

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, int flags)
{
	int index = SdataDrawCalls;
	if (index < 32) {
		SdataDrawShape[index] = (int)(size_t)shapefile;
		SdataDrawNum[index] = shapenum;
		SdataDrawX[index] = x;
		SdataDrawY[index] = y;
		SdataDrawWindow[index] = (int)window;
		SdataDrawFlags[index] = flags;
		SdataDrawTheater[index] = IsTheaterShape ? 1 : 0;
	}
	SdataDrawCalls++;
}

SmudgeClass::SmudgeClass(SmudgeType type, COORDINATE pos) : Type(type), Pos(pos)
{
	int index = SdataCreateCalls;
	if (index < 32) {
		SdataCreateType[index] = (int)type;
		SdataCreateCoord[index] = (unsigned int)pos;
	}
	SdataCreateCalls++;
}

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
