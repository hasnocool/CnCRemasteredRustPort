#include "aadata_td.h"
BuildingHeap Buildings;
TheaterType LastTheater = THEATER_TEMPERATE;
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};
static int CNC_Air_Type_TD = -1;
static int CNC_Air_House_TD = -1;
static int CNC_Res_Factor_TD = 0;
static int CNC_CanBuild_TD = 0;
void CNC_Record_Aircraft_TD(int type, int house) { CNC_Air_Type_TD = type; CNC_Air_House_TD = house; }
int CNC_Resolution_Factor_TD(void) { return CNC_Res_Factor_TD; }
bool HouseClass::Can_Build(AircraftType, HousesType) const { return CNC_CanBuild_TD != 0; }
WeaponTypeClass const Weapons[WEAPON_COUNT] = {
	{0,125,40,0x0580,0,0},
	{0,25,50,0x0400,0,0},
	{0,1,7,0x01C0,0,0},
	{0,15,20,0x0200,0,0},
	{0,30,60,0x0400,0,0},
	{0,35,50,0x0200,0,0},
	{0,50,50,0x0200,0,0},
	{0,80,70,0x0200,0,0},
	{0,50,60,0x0340,0,0},
	{0,25,60,0x0400,0,0},
	{0,30,50,0x04C0,0,0},
	{0,40,80,0x04C0,0,0},
	{0,40,60,0x0600,0,0},
	{0,75,80,0x0500,0,0},
	{0,75,80,0x0600,0,0},
	{0,150,65,0x0600,0,0},
	{0,15,30,0x0400,0,0},
	{0,60,35,0x0780,0,0},
	{0,60,40,0x0680,0,0},
	{0,100,20,0x0480,0,0},
	{0,200,90,0x0780,0,0},
	{0,50,50,0x0780,0,0},
	{0,100,200,0x0A00,0,0},
	{0,100,30,0x0180,0,0},
	{0,155,30,0x0180,0,0}
};
extern "C" int CNC_AircraftTD_Type_Get(void) { return CNC_Air_Type_TD; }
extern "C" int CNC_AircraftTD_House_Get(void) { return CNC_Air_House_TD; }
extern "C" void CNC_AircraftTD_Res_Set(int v) { CNC_Res_Factor_TD = v; }
extern "C" void CNC_AircraftTD_CanBuild_Set(int v) { CNC_CanBuild_TD = v; }
extern "C" void CNC_AircraftTD_LastTheater_Set(int v) { LastTheater = (TheaterType)v; }
extern "C" int CNC_AircraftTD_LastTheater_Get(void) { return (int)LastTheater; }
extern "C" void * CNC_AircraftTD_Buildings_Ptr(int i) { return Buildings.ActivePointers[i]; }
extern "C" void CNC_AircraftTD_Buildings_Set(int count) { Buildings.ActiveCount = count; }
