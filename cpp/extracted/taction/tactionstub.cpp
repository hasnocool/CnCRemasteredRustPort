#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// tactionstub.cpp -- recorder definitions for REDALERT/TACTION.CPP closure.
// Translated with the unit; lib.rs mirrors the record accessors.
#include "tactionstub.h"
#include <cstdio>
#include <cstring>

static TactionStubRecord record;
static HouseClass HouseTable[32];
static HouseTypeClass HouseTypeTable[32];
static RemapControlType SchemeInstance;
static TriggerClass TriggerTable[64];
static GraphicBufferPage LogicPageInstance;

TeamTypeListClass TeamTypes;
TriggerTypeListClass TriggerTypes;
DynamicVectorClass<TriggerClass *> Triggers;
DynamicVectorClass<BuildingClass *> Buildings;
DynamicVectorClass<UnitClass *> Units;
DynamicVectorClass<InfantryClass *> Infantry;
DynamicVectorClass<AircraftClass *> Aircraft;
MapClass Map;
ScenarioClass Scen;
RuleClass Rule;
SessionClass Session;
ThemeClass Theme;
PaletteClass GamePalette;
GraphicBufferClass SeenPage;
GraphicBufferPage * LogicPage = &LogicPageInstance;
HouseClass * PlayerPtr = 0;
int ScenarioInit = 0;
int NewINIFormat = 0;
char * TutorialText[1024];
RemapControlType ColorRemaps[PCOLOR_COUNT];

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

void TeamTypeClass::Create_One_Of(void) { record.CreateTeamCalls++; }
void TeamTypeClass::Destroy_All_Of(void) { record.DestroyTeamCalls++; }
void HouseClass::Begin_Production(void) { record.BeginProductionCalls++; }
void HouseClass::Do_All_To_Hunt(void) { record.DoAllHuntCalls++; }
void HouseClass::Flag_To_Win(void) { record.FlagWinCalls++; }
void HouseClass::Flag_To_Lose(void) { record.FlagLoseCalls++; }
void SuperWeaponClass::Enable(bool one_time, bool forced)
{
	(void)forced;
	record.SuperEnableCalls++;
	record.SuperEnableOneTime = one_time ? 1 : 0;
}

TARGET TriggerClass::As_Target(void) const { return (TARGET)(uintptr_t)this; }
void TriggerClass::Spring(int event, int house, int object, bool forced)
{
	(void)event; (void)house; (void)object; (void)forced;
	record.SpringCalls++;
}
TriggerClass * Find_Or_Make(TriggerTypeClass * ttype)
{
	int id = TriggerTypes.Logical_ID(ttype);
	if (id < 0) id = 0;
	return &TriggerTable[id & 63];
}
void Detach_This_From_All(TARGET target)
{
	(void)target;
	record.DetachAllCalls++;
}

void TechnoClass::Take_Damage(int damage, int distance, int warhead, int attacker, bool force)
{
	(void)distance; (void)warhead; (void)attacker; (void)force;
	record.TakeDamageCalls++;
	record.LastDamage = damage;
}
void ObjectClass::Take_Damage(int damage, int distance, int warhead, int attacker, bool force)
{
	(void)distance; (void)warhead; (void)attacker; (void)force;
	record.TakeDamageCalls++;
	record.LastDamage = damage;
}
void BuildingClass::Assign_Mission(int mission)
{
	(void)mission;
	record.AssignMissionCalls++;
}

void SidebarColumnStub::Flag_To_Redraw(void) { record.ColumnRedrawCalls++; }
void MapClass::Encroach_Shadow(HouseClass * house) { (void)house; record.EncroachCalls++; }
void MapClass::Sight_From(CELL cell, int radius, HouseClass * house, bool show)
{
	(void)cell; (void)house; (void)show;
	record.SightCalls++;
	record.LastSightRadius = radius;
}
void MapClass::Map_Cell(CELL cell, HouseClass * house)
{
	(void)cell; (void)house;
	record.MapCellCalls++;
}
void MapClass::Redraw_Tab(void) { record.RedrawTabCalls++; }
void MapClass::Flag_To_Redraw(bool redraw) { (void)redraw; record.MapFlagRedrawCalls++; }
void MapClass::Destroy_Bridge_At(CELL cell)
{
	record.DestroyBridgeCalls++;
	record.LastBridgeCell = cell;
}
void MapClass::Add(int rtti, int id)
{
	(void)rtti; (void)id;
	record.MapAddCalls++;
}

void ScenarioClass::Set_Global_To(int index, bool value)
{
	record.SetGlobalCalls++;
	record.LastGlobalIndex = index;
	record.LastGlobalValue = value ? 1 : 0;
	if (index >= 0 && index < 30) GlobalFlags[index] = value;
}

void MessageListClass::Add_Message(void *source, int id, char *text, int color, int flags, int delay)
{
	(void)source; (void)text; (void)flags;
	record.AddMessageCalls++;
	record.LastMessageId = id;
	record.LastMessageColor = color;
	record.LastMessageDelay = delay;
}

void ThemeClass::Queue_Song(ThemeType theme)
{
	record.QueueSongCalls++;
	record.LastSong = theme;
}
void PaletteClass::Set(void) { record.PaletteSetCalls++; }
void GraphicBufferClass::Clear(void) { record.SeenClearCalls++; }
void GraphicBufferPage::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2;
	record.FillRectCalls++;
	record.LastFillColor = color;
}

AnimClass::AnimClass(int type, COORDINATE coord) : Type(type), Coord(coord)
{
	record.AnimCalls++;
	record.LastAnimType = type;
	record.LastAnimCoord = (cnc_long)coord;
}

COORDINATE Cell_Coord(CELL cell) { return (COORDINATE)cell * 256; }
bool Do_Reinforcements(TeamTypeClass * team)
{
	(void)team;
	record.DoReinforcementsCalls++;
	return record.DoReinforcementsResult != 0;
}
bool Is_Target_TeamType(TARGET target) { (void)target; return record.IsTargetTeamResult != 0; }
TeamTypeClass * As_TeamType(TARGET target)
{
	cnc_long idx = (cnc_long)(uintptr_t)target % 64;
	if (idx < 0) idx += 64;
	return TeamTypes.Raw_Ptr((int)idx);
}
bool Is_Target_TriggerType(TARGET target) { (void)target; return record.IsTargetTriggerResult != 0; }
TriggerTypeClass * As_TriggerType(TARGET target)
{
	cnc_long idx = (cnc_long)(uintptr_t)target % 64;
	if (idx < 0) idx += 64;
	return TriggerTypes.Raw_Ptr((int)idx);
}
void Sidebar_Glyphx_Add(int rtti, int id, HouseClass * house)
{
	(void)rtti; (void)id; (void)house;
	record.SidebarGlyphxCalls++;
}
void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Play_Movie(VQType movie, ThemeType theme, bool clrscrn, bool immediate)
{
	(void)theme; (void)clrscrn; (void)immediate;
	record.PlayMovieCalls++;
	record.LastMovie = movie;
}
void Sound_Effect(VocType sound)
{
	record.SoundCalls++;
	record.LastSound = sound;
}
void Speak(VoxType speech)
{
	record.SpeakCalls++;
	record.LastSpeech = speech;
}

RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	SchemeInstance.Shadow = record.SchemeShadow;
	return &SchemeInstance;
}

void Conquer_Clip_Text_Print(char const *text, int x, int y, RemapControlType *scheme, int color, int flags, int width, int *tabs)
{
	(void)x; (void)y; (void)scheme; (void)color; (void)flags; (void)width; (void)tabs;
	record.ClipTextCalls++;
	if (text) {
		std::snprintf(record.LastClipText, sizeof(record.LastClipText), "%s", text);
	}
}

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

extern "C" {
TactionStubRecord *CNC_TACTION_Record_Get(void) { return &record; }
void CNC_TACTION_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(HouseTable, 0, sizeof(HouseTable));
	for (int i = 0; i < 32; i++) {
		HouseTable[i].Class = &HouseTypeTable[i];
		HouseTypeTable[i].House = (HousesType)i;
	}
	memset(&Scen, 0, sizeof(Scen));
	memset(&Map, 0, sizeof(Map));
	memset(&Session, 0, sizeof(Session));
	memset(&Rule, 0, sizeof(Rule));
	TeamTypes.Count_ = 0;
	memset(TeamTypes.Items, 0, sizeof(TeamTypes.Items));
	TriggerTypes.Count_ = 0;
	memset(TriggerTypes.Items, 0, sizeof(TriggerTypes.Items));
	Triggers.Count_ = 0;
	memset(Triggers.Items, 0, sizeof(Triggers.Items));
	Buildings.Count_ = 0;
	memset(Buildings.Items, 0, sizeof(Buildings.Items));
	Units.Count_ = 0;
	memset(Units.Items, 0, sizeof(Units.Items));
	Infantry.Count_ = 0;
	memset(Infantry.Items, 0, sizeof(Infantry.Items));
	Aircraft.Count_ = 0;
	memset(Aircraft.Items, 0, sizeof(Aircraft.Items));
	PlayerPtr = 0;
	ScenarioInit = 0;
	NewINIFormat = 0;
	LogicPage = &LogicPageInstance;
}
void CNC_TACTION_Scheme_Set(int shadow) { record.SchemeShadow = shadow; }
void CNC_TACTION_Reinforcements_Set(int result) { record.DoReinforcementsResult = result; }
void CNC_TACTION_IsTarget_Set(int team_result, int trigger_result)
{
	record.IsTargetTeamResult = team_result;
	record.IsTargetTriggerResult = trigger_result;
}
} /* extern "C" */
