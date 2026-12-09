// The behavioural half of the `tdata` closure.
//
//   * `TerrainTypes` -- the fixed heap `INIT.CPP` sizes with
//     `Set_Heap(TERRAIN_COUNT)`; the bounded storage is in `tdatastub.h`.
//   * `Theaters` / `LastTheater` -- the shipped theater table
//     (`CONST.CPP:649-653`) and the current-theater global (`EXTERNS.H:403`).
//   * `IsTheaterShape` / `Get_Radar_Icon` -- the radar-icon recorder. The
//     shipped `Init` asks for a three-frame icon at zoom 3; the icon is
//     imagery, so the stub records the request and answers NULL (see
//     `tdatastub.h`, reduction 2).
//   * `TerrainClass` -- the transitory object the two creation routines
//     construct. The shipped constructor's map placement is `TERRAIN.CPP`,
//     not this unit; the recorder keeps the type and cell it was handed and
//     hands back a stable object.
//   * `stricmp` -- the MSVC CRT `char` comparison `From_Name` calls.
#include "tdata.h"

#include <ctype.h>

TFixedIHeapClass TerrainTypes;

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE","TEMPERAT","TEM"},
	{"SNOW","SNOW","SNO"},
	{"INTERIOR","INTERIOR","INT"},
};

TheaterType LastTheater = THEATER_NONE;

bool IsTheaterShape = false;

int TdataRadarCalls = 0;
int TdataRadarShape[32];
int TdataRadarNum[32];
int TdataRadarFrames[32];
int TdataRadarZoom[32];

int TdataCreateCalls = 0;
int TdataCreateType[32];
int TdataCreateCell[32];

void const *Get_Radar_Icon(void const * shapefile, int shapenum, int frames,
	int zoomfactor)
{
	int index = TdataRadarCalls;
	if (index < 32) {
		TdataRadarShape[index] = (int)(size_t)shapefile;
		TdataRadarNum[index] = shapenum;
		TdataRadarFrames[index] = frames;
		TdataRadarZoom[index] = zoomfactor;
	}
	TdataRadarCalls++;
	return(NULL);
}

TerrainClass::TerrainClass(TerrainType type, CELL cell) : Type(type), Cell(cell)
{
	int index = TdataCreateCalls;
	if (index < 32) {
		TdataCreateType[index] = (int)type;
		TdataCreateCell[index] = (int)cell;
	}
	TdataCreateCalls++;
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
