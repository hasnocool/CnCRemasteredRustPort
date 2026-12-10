// Bounded stub-routing attempt for `REDALERT/DLLInterface.cpp` (5264 own
// live lines, shipped defines; Lane H2).
//
// The umbrella route walls at `win32lib/ddraw.h:46 CLSID_DirectDraw`
// (cpp2rust abort, Lane H1). This stub routes `function.h` away from the
// umbrella and supplies only the scalar/COM surface that is cheap to pin
// from the shipped headers (win32shim windows.h types, INVALID_HANDLE_VALUE
// -- the TD abort spelling, supplied here too so the class of failure is
// the game object model, not a Win32 scalar -- SAFEARRAY/HRESULT, CELL/
// COORDINATE, the scenario/house/window enums, SHAPE_BUFFER_SIZE,
// MAP_MAX_CELL_*). It deliberately does NOT model the game core: the body
// reaches 45 *Class names, ~160 distinct methods and ~150 static calls
// (Session/Map/House/Techno/Object/Sidebar/...), which is the recorded
// game-core stub-model wall, not a routing defect. The routed extraction
// plus this header is the attempt artifact; clang/cpp2rust first-error
// classes are recorded in .omo/evidence/lane-h2-dllinterface.md.
#ifndef DLLINTERFACE_STUB_H
#define DLLINTERFACE_STUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#ifndef INVALID_HANDLE_VALUE
#define INVALID_HANDLE_VALUE ((void *)-1)
#endif

#define _MAX_PATH 260
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define SHAPE_BUFFER_SIZE 131072L
#define REFRESH_EOL 32767
#define MAP_MAX_CELL_WIDTH 128
#define MAP_MAX_CELL_HEIGHT 128

typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

typedef enum ScenarioPlayerEnum : char {
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_SPAIN,
	SCEN_PLAYER_GREECE,
	SCEN_PLAYER_USSR,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;

typedef enum ScenarioDirEnum : char {
	SCEN_DIR_NONE = -1,
	SCEN_DIR_EAST,
	SCEN_DIR_WEST,
	SCEN_DIR_COUNT,
	SCEN_DIR_FIRST = 0
} ScenarioDirType;

typedef enum ScenarioVarEnum : char {
	SCEN_VAR_NONE = -1,
	SCEN_VAR_A,
	SCEN_VAR_B,
	SCEN_VAR_C,
	SCEN_VAR_D,
	SCEN_VAR_COUNT,
	SCEN_VAR_LOSE,
	SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef short CELL;
typedef unsigned int COORDINATE;

typedef long HRESULT;
typedef struct tagSAFEARRAYBOUND {
	long lLbound;
	unsigned long cElements;
} SAFEARRAYBOUND;
typedef struct tagSAFEARRAY {
	unsigned short vt;
	unsigned int dims;
	unsigned long cElements;
	void *data;
} SAFEARRAY;
#define VT_UI1 17
#define VT_I4 3
#define SUCCEEDED(hr) ((hr) >= 0)
SAFEARRAY *SafeArrayCreate(unsigned short vt, unsigned int dims, SAFEARRAYBOUND *bounds);
HRESULT SafeArrayAccessData(SAFEARRAY *psa, void **ppvData);
HRESULT SafeArrayUnaccessData(SAFEARRAY *psa);

#endif
