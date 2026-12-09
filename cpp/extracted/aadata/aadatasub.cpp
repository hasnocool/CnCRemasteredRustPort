// The behavioural half of the `aadata` closure.
//
//   * `AircraftTypes` -- the fixed heap `INIT.CPP:253` sizes with
//     `Set_Heap(AIRCRAFT_COUNT)`; the bounded storage is in `aadatasub.h`.
//   * `CNC_Record_Aircraft` -- the construction `Create_One_Of` performs, so
//     the differential harness can observe it without an object model.
#include "aadata.h"

TFixedIHeapClass AircraftTypes;

static int CNC_Aircraft_Type;
static int CNC_Aircraft_House;

void CNC_Record_Aircraft(int type, int house)
{
	CNC_Aircraft_Type = type;
	CNC_Aircraft_House = house;
}

extern "C" int CNC_Aircraft_Type_Get(void)
{
	return CNC_Aircraft_Type;
}

extern "C" int CNC_Aircraft_House_Get(void)
{
	return CNC_Aircraft_House;
}
