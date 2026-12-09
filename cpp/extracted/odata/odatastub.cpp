// The state and collaborators `REDALERT/ODATA.CPP` reaches.
//
// The overlay types themselves are the unit's statics and its fixed heap;
// this file carries the theatre names, the `Map` state `Draw_It` reads, the
// archive recorder, the radar/draw recorders, the heap counters, and the
// `OverlayClass` constructor recorder.
#include "odatastub.h"

#include <ctype.h>

static CNC_Overlay_Record Record;
static unsigned char CNC_Radar_Data[64];

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE", "TEMPERAT", "TEM"},
	{"SNOW", "SNOW", "SNO"},
	{"INTERIOR", "INTERIOR", "INT"},
};

TheaterType LastTheater = THEATER_NONE;
bool IsTheaterShape = false;
MapClass Map;
TFixedIHeapClass OverlayTypes;

extern "C" CNC_Overlay_Record const * CNC_Overlay_Record_Get(void)
{
	return (&Record);
}

extern "C" void CNC_Overlay_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

void const * MFCD::Retrieve(char const * filename)
{
	Record.RetrieveCalls++;
	if (filename) {
		strncpy(Record.RetrieveName, filename, sizeof(Record.RetrieveName) - 1);
		Record.RetrieveName[sizeof(Record.RetrieveName) - 1] = 0;
		if (Record.RetrieveCalls <= 32) {
			strncpy(Record.RetrieveNames[Record.RetrieveCalls - 1], filename,
				sizeof(Record.RetrieveNames[0]) - 1);
			Record.RetrieveNames[Record.RetrieveCalls - 1]
				[sizeof(Record.RetrieveNames[0]) - 1] = 0;
		}
	}
	return (CNC_Radar_Data);
}

void const * Get_Radar_Icon(void const * shapefile, int shapenum, int frames,
	int zoomfactor)
{
	Record.RadarIconCalls++;
	Record.RadarShape = (int)(size_t)shapefile;
	Record.RadarFrame = shapenum;
	Record.RadarFrames = frames;
	Record.RadarZoom = zoomfactor;
	return (0);
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata,
	void const * ghostdata)
{
	(void)window;
	(void)fadingdata;
	(void)ghostdata;
	Record.DrawCalls++;
	Record.DrawShape = (int)(size_t)shapefile;
	Record.DrawFrame = shapenum;
	Record.DrawX = x;
	Record.DrawY = y;
	Record.DrawFlags = (int)flags;
}

void _makepath(char * buffer, char const * drive, char const * dir,
	char const * fname, char const * ext)
{
	char * p = buffer;
	if (drive && *drive) {
		while (*drive) *p++ = *drive++;
		*p++ = ':';
	}
	if (dir && *dir) {
		while (*dir) *p++ = *dir++;
		*p++ = '\\';
	}
	if (fname) {
		while (*fname) *p++ = *fname++;
	}
	if (ext) {
		while (*ext) *p++ = *ext++;
	}
	*p = 0;
}

int stricmp(char const * a, char const * b)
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

void CNC_Overlay_Heap_Alloc(void)
{
	Record.HeapAllocCalls++;
}

void CNC_Overlay_Heap_Free(void)
{
	Record.HeapFreeCalls++;
}

OverlayClass::OverlayClass(OverlayType type, CELL pos, HousesType house)
	: ObjectClass(), Type(type), Cell(pos)
{
	(void)house;
	Record.OverlayConstructed++;
	Record.OverlayType = (int)type;
	Record.OverlayCell = (int)pos;
}
