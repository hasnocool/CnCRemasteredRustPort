#include "scenstub.h"
#include "scenario.h"
PaletteClass OriginalPalette, GamePalette;
OptionsClass Options;
ThemeClass Theme;
SessionClass2 Session;
MapClass Map;
RemapControlType ColorRemaps[32];
TriggerHeap Triggers;
SidebarClass Sidebar;
int RequiredCD, IsTanyaDead, SaveTanya, ScenarioInit, PreserveVQAScreen;
bool SpawnedFromWChat, UseGlyphXStartLocations;
void Display_Briefing_Text_GlyphX(){}
void GlyphX_Assign_Houses(void){}
char * Text_String(int){ static char buf[2]; buf[0]=0; return buf; }

ScenarioClass Scen;
CCINIClass RuleINI;
RulesClass Rule;
GraphicBufferClass VisiblePage, HidPage, SeenPage, SeenBuff, BlackPalette;
KeyboardClass * Keyboard = nullptr;
int GameActive, FontHeight, FontYSpacing, CountDownTimer, ScenarioCRC;
char * VQName[256];
HouseClass * PlayerPtr = nullptr;
HeapStub<BuildingClass*> Buildings;
HeapStub<UnitClass*> Units;
HeapStub<InfantryClass*> Infantry;
HeapStub<VesselClass*> Vessels;
HeapStub<AircraftClass*> Aircraft;
HeapStub<HouseClass*> Houses;
HeapStub<TriggerTypeClass*> TriggerTypes;
HeapStub<InfantryTypeClass*> InfantryTypes;
TriggerListStub MapTriggers, LogicTriggers;
TriggerListStub HouseTriggers[32];
CarryoverClass * Carryover = nullptr;
SurfacesRec AllSurfaces;
ScoreRec Score;
BaseRec Base;
LogicRec Logic;
CurrentObjectRec CurrentObject;
SpecialRec Special;
bool Debug_Map;
char _ShapeBuffer[2048];
int BuildLevel;
bool RunningAsDLL;
int NewINIFormat;
