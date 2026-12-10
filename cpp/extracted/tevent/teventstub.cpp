// teventstub.cpp -- recorder definitions for REDALERT/TEVENT.CPP closure.
// Translated with the unit; lib.rs mirrors the record accessors.
#include "teventstub.h"
#include <cstdio>
#include <cstring>

static TeventStubRecord record;
static HouseClass HouseTable[32];
static RemapControlType SchemeInstance;

TeamTypeListClass TeamTypes;
TeamListClass Teams;
ScenarioClass Scen;
RemapControlType ColorRemaps[PCOLOR_COUNT];
GraphicBufferClass * LogicPage = 0;
int NewINIFormat = 0;

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	int idx = (int)house;
	if (idx < 0 || idx >= 32) return 0;
	return &HouseTable[idx];
}

TeamTypeClass * TeamTypeClass::From_Name(char const * name)
{
	if (!name) return 0;
	for (int i = 0; i < TeamTypes.Count_; i++) {
		if (TeamTypes.Items[i] && strcmp(TeamTypes.Items[i]->Name, name) == 0) {
			return TeamTypes.Items[i];
		}
	}
	return 0;
}

RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	SchemeInstance.Shadow = record.SchemeShadow;
	return &SchemeInstance;
}

void GraphicBufferClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2;
	record.FillRectCalls++;
	record.LastFillColor = color;
}

void Conquer_Clip_Text_Print(char const *text, int x, int y, RemapControlType *scheme, int color, int flags, int width, int *tabs)
{
	(void)x; (void)y; (void)scheme; (void)color; (void)flags; (void)width; (void)tabs;
	record.ClipTextCalls++;
	if (text) {
		std::snprintf(record.LastClipText, sizeof(record.LastClipText), "%s", text);
	}
}

extern "C" {
TeventStubRecord *CNC_TEVENT_Record_Get(void) { return &record; }
void CNC_TEVENT_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(HouseTable, 0, sizeof(HouseTable));
	for (int i = 0; i < 32; i++) {
		HouseTable[i].JustBuiltStructure = STRUCT_NONE;
	}
	memset(&Scen, 0, sizeof(Scen));
	memset(TeamTypes.Items, 0, sizeof(TeamTypes.Items));
	TeamTypes.Count_ = 0;
	memset(Teams.Items, 0, sizeof(Teams.Items));
	Teams.Count_ = 0;
	NewINIFormat = 0;
	LogicPage = 0;
}
void CNC_TEVENT_Scheme_Set(int shadow) { record.SchemeShadow = shadow; }
} /* extern "C" */


extern "C" int stricmp(char const *a, char const *b)
{
	if (!a) a = "";
	if (!b) b = "";
	while (*a && *b) {
		int ca = (unsigned char)*a;
		int cb = (unsigned char)*b;
		if (ca >= 'A' && ca <= 'Z') ca += 32;
		if (cb >= 'A' && cb <= 'Z') cb += 32;
		if (ca != cb) return ca - cb;
		a++;
		b++;
	}
	return (unsigned char)*a - (unsigned char)*b;
}
