// The state and linkage the `object_td` closure keeps out of the translation.
//
// Everything here is foreign runtime the shipped `OBJECT.CPP` bodies reach
// through `function.h`: the map/logic/selection/vector globals, the player
// pointer and game flags, and the knob recorders `Modify_Damage`
// (`COMBAT.CPP`), `Target_Legal` (`TARGET.CPP`), `MixFileClass::Retrieve` /
// `Hires_Retrieve` (shape loaders), `Draw_It` (the shipped pure virtual),
// `MonoClass` (the CHEAT_KEYS debug display) and `Unselect_All`
// (`CONQUER.CPP:2497`, loop transcribed over the recorder list). The Rust
// side carries the same state in `rust/cnc_object_td/src/lib.rs` plus the
// patch raft, and the harness drives both with the same calls.
#include "object.h"
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

MapClass Map;
LogicClass Logic;
SelectedObjectsType CurrentObject;
HouseVector Houses;
TeamVector Teams;
UnitVector Units;
InfantryVector Infantry;
AircraftVector Aircraft;
BuildingVector Buildings;
BulletVector Bullets;
AnimVector Anims;
SpecialClass Special;
GraphicViewPortClass * LogicPage = 0;
HouseClass * PlayerPtr = 0;
bool GameActive = true;
int ScenarioInit = 0;
GameType GameToPlay = GAME_NORMAL;
bool Debug_Map = false;
bool Debug_Unshroud = false;

/* `ABSTRACT.CPP`'s constructor body, verbatim. */
AbstractTypeClass::AbstractTypeClass(int name, char const * ini)
{
	Name = name;
	strncpy((char *)IniName, ini, sizeof(IniName));
	((char &)IniName[sizeof(IniName)-1]) = '\0';
}

/* `OBJECT.H:250-251` declares these; no Tiberian Dawn body defines them, so
** the empty bodies exist only so the class links (the `missionstub.cpp`
** convention). */
void ObjectClass::Code_Pointers(void) {}
void ObjectClass::Decode_Pointers(void) {}

/* The `Draw_It` recorder: the shipped pure virtual's stand-in. */
static int DrawItCalls = 0;
static int DrawItX = 0;
static int DrawItY = 0;
static int DrawItWindow = 0;
void ObjectClass::Draw_It(int x, int y, WindowNumberType window)
{
	DrawItCalls++;
	DrawItX = x;
	DrawItY = y;
	DrawItWindow = (int)window;
}

/* `COMBAT.CPP:69`'s `Modify_Damage`, as a knob recorder: identity unless
** the harness sets a return value. */
static int ModifyDamageReturn = -1;
static int ModifyDamageCalls = 0;
static int ModifyDamageLastDamage = 0;
static int ModifyDamageLastDistance = 0;
static int ModifyDamageLastWarhead = 0;
static int ModifyDamageLastArmor = 0;
int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance)
{
	ModifyDamageCalls++;
	ModifyDamageLastDamage = damage;
	ModifyDamageLastDistance = distance;
	ModifyDamageLastWarhead = (int)warhead;
	ModifyDamageLastArmor = (int)armor;
	if (ModifyDamageReturn >= 0) return ModifyDamageReturn;
	return damage;
}

/* `TARGET.CPP:399`'s `Target_Legal`, as a knob recorder: the shipped first
** line (`target == TARGET_NONE` is illegal) unless set. */
static int TargetLegalReturn = -1;
static int TargetLegalCalls = 0;
bool Target_Legal(TARGET target)
{
	TargetLegalCalls++;
	if (TargetLegalReturn >= 0) return TargetLegalReturn != 0;
	return target != TARGET_NONE;
}

/* Shape-load recorders: a deterministic FNV-1a hash of the requested name,
** cast to a pointer, so `One_Time`'s two assignments are observable and
** identical on both sides. */
static int RetrieveCalls = 0;
static int RetrieveLastHash = 0;
static int HiresCalls = 0;
static int HiresLastHash = 0;
static int NameHash(char const * name)
{
	unsigned int h = 2166136261u;
	if (name) {
		while (*name) { h ^= (unsigned char)*name; h *= 16777619u; name++; }
	}
	return (int)(h & 0xFFFFu);
}
void const * MixFileClass::Retrieve(char const * name)
{
	RetrieveCalls++;
	RetrieveLastHash = NameHash(name);
	return (void const *)(uintptr_t)(0xC0FFEE00u + (unsigned int)RetrieveLastHash);
}
void const * Hires_Retrieve(char const * name)
{
	HiresCalls++;
	HiresLastHash = NameHash(name);
	return (void const *)(uintptr_t)(0xC0FFEE00u + (unsigned int)HiresLastHash);
}

/* `CONQUER.CPP:2497`'s `Unselect_All` loop, transcribed over the recorder
** list (the `GlyphX_Debug_Print` failure note dropped). */
static int UnselectAllCalls = 0;
void Unselect_All(void)
{
	UnselectAllCalls++;
	while (CurrentObject.Count()) {
		int count_before = CurrentObject.Count();
		CurrentObject[0]->Unselect();
		if (count_before <= CurrentObject.Count()) {
			CurrentObject.Delete(HOUSE_NONE, CurrentObject[0]);
		}
	}
}

/* The `MonoClass` recorder (the CHEAT_KEYS debug display). */
static int MonoTextCalls = 0;
static int MonoLastTextX = 0;
static int MonoLastTextY = 0;
static char MonoLastText[64] = "";
static int MonoCursorX = 0;
static int MonoCursorY = 0;
static char MonoPrintfBuf[256] = "";
void MonoClass::Text_Print(char const * text, int x, int y)
{
	MonoTextCalls++;
	MonoLastTextX = x;
	MonoLastTextY = y;
	strncpy(MonoLastText, text ? text : "", sizeof(MonoLastText) - 1);
	MonoLastText[sizeof(MonoLastText) - 1] = '\0';
}
void MonoClass::Set_Cursor(int x, int y)
{
	MonoCursorX = x;
	MonoCursorY = y;
}
void MonoClass::Printf(char const * fmt, ...)
{
	va_list args;
	va_start(args, fmt);
	vsnprintf(MonoPrintfBuf, sizeof(MonoPrintfBuf), fmt, args);
	va_end(args);
}

extern "C" {
void CNC_ObjectCpp_World_Reset(void)
{
	Map = MapClass();
	Logic = LogicClass();
	CurrentObject.Clear_All();
	Special = SpecialClass();
	GameActive = true;
	ScenarioInit = 0;
	GameToPlay = GAME_NORMAL;
	Debug_Map = false;
	Debug_Unshroud = false;
	PlayerPtr = 0;
	if (LogicPage) { *LogicPage = GraphicViewPortClass(); }
	DrawItCalls = 0; DrawItX = 0; DrawItY = 0; DrawItWindow = 0;
	ModifyDamageReturn = -1; ModifyDamageCalls = 0;
	ModifyDamageLastDamage = 0; ModifyDamageLastDistance = 0;
	ModifyDamageLastWarhead = 0; ModifyDamageLastArmor = 0;
	TargetLegalReturn = -1; TargetLegalCalls = 0;
	RetrieveCalls = 0; RetrieveLastHash = 0;
	HiresCalls = 0; HiresLastHash = 0;
	UnselectAllCalls = 0;
	MonoTextCalls = 0; MonoLastTextX = 0; MonoLastTextY = 0; MonoLastText[0] = '\0';
	MonoCursorX = 0; MonoCursorY = 0; MonoPrintfBuf[0] = '\0';
	Houses.n = 0; Teams.n = 0; Units.n = 0; Infantry.n = 0;
	Aircraft.n = 0; Buildings.n = 0; Bullets.n = 0; Anims.n = 0;
}
int CNC_ObjectCpp_DrawIt_Calls(void) { return DrawItCalls; }
int CNC_ObjectCpp_DrawIt_X(void) { return DrawItX; }
int CNC_ObjectCpp_DrawIt_Y(void) { return DrawItY; }
int CNC_ObjectCpp_DrawIt_Window(void) { return DrawItWindow; }
void CNC_ObjectCpp_Set_ModifyDamage(int value) { ModifyDamageReturn = value; }
int CNC_ObjectCpp_ModifyDamage_Calls(void) { return ModifyDamageCalls; }
int CNC_ObjectCpp_ModifyDamage_LastDamage(void) { return ModifyDamageLastDamage; }
int CNC_ObjectCpp_ModifyDamage_LastDistance(void) { return ModifyDamageLastDistance; }
int CNC_ObjectCpp_ModifyDamage_LastWarhead(void) { return ModifyDamageLastWarhead; }
int CNC_ObjectCpp_ModifyDamage_LastArmor(void) { return ModifyDamageLastArmor; }
void CNC_ObjectCpp_Set_TargetLegal(int value) { TargetLegalReturn = value; }
int CNC_ObjectCpp_TargetLegal_Calls(void) { return TargetLegalCalls; }
int CNC_ObjectCpp_Retrieve_Calls(void) { return RetrieveCalls; }
int CNC_ObjectCpp_Retrieve_LastHash(void) { return RetrieveLastHash; }
int CNC_ObjectCpp_Hires_Calls(void) { return HiresCalls; }
int CNC_ObjectCpp_Hires_LastHash(void) { return HiresLastHash; }
int CNC_ObjectCpp_Mono_TextCalls(void) { return MonoTextCalls; }
int CNC_ObjectCpp_Mono_LastTextX(void) { return MonoLastTextX; }
int CNC_ObjectCpp_Mono_LastTextY(void) { return MonoLastTextY; }
const char * CNC_ObjectCpp_Mono_LastText(void) { return MonoLastText; }
int CNC_ObjectCpp_Mono_CursorX(void) { return MonoCursorX; }
int CNC_ObjectCpp_Mono_CursorY(void) { return MonoCursorY; }
const char * CNC_ObjectCpp_Mono_PrintfBuf(void) { return MonoPrintfBuf; }
void CNC_ObjectCpp_Mono_Reset(void)
{
	MonoTextCalls = 0; MonoLastTextX = 0; MonoLastTextY = 0; MonoLastText[0] = '\0';
	MonoCursorX = 0; MonoCursorY = 0; MonoPrintfBuf[0] = '\0';
}
int CNC_ObjectCpp_UnselectAll_Calls(void) { return UnselectAllCalls; }
}
