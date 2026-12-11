#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The state the findpath closure keeps out of the translation. The Rust
// side carries the identical state in `tools/patch_findpath_output.py`'s
// published definitions; the differential harness drives both with the
// same tables and compares every observable.
#include "findpath.h"

/* CONST.CPP:379-388, verbatim. */
CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W),
	-(MAP_CELL_W - 1),
	1,
	MAP_CELL_W + 1,
	MAP_CELL_W,
	MAP_CELL_W - 1,
	-1,
	-(MAP_CELL_W + 1)
};

int CNC_Findpath_BenchBegins = 0;
int CNC_Findpath_BenchEnds = 0;
cnc_long PathCount = 0;
MoveType CNC_Findpath_CanEnterTable[MAP_CELL_TOTAL] = {};
bool CNC_Findpath_UseCanEnterTable = false;
MoveType CNC_Findpath_DefaultMove = MOVE_OK;
int CNC_Findpath_RiskValue = 0;
HousesType CNC_Findpath_OwnerValue = HOUSE_NONE;
int CNC_Findpath_ThreatTable[MAP_CELL_TOTAL] = {};
bool CNC_Findpath_UseThreatTable = false;
int CNC_Findpath_DefaultThreat = 0;

SessionClass Session;
MapClass Map;
