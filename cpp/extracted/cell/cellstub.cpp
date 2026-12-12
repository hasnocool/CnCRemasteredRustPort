#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The recorder definitions and global state for `house.cpp` -- the Tiberian
// Dawn copy. This translation unit is the harness's second TU and is not
// translated; the Rust side carries the same recorders in `lib.rs`.
#include "cellstub.h"
#include "cell.h"

cnc_long Frame = 0;
MapClass Map;
DynamicVectorClass<HouseClass *> Houses;
HouseClass * PlayerPtr = 0;
unsigned BuildLevel = 0;
int ScenarioInit = 0;
RulesClass Rule;
SessionClass Session;
ScenarioClass Scen;
DynamicVectorClass<TeamClass *> Teams;
DynamicVectorClass<TriggerClass *> Triggers;
DynamicVectorClass<BuildingClass *> Buildings;
DynamicVectorClass<UnitClass *> Units;
DynamicVectorClass<InfantryClass *> Infantry;
DynamicVectorClass<AircraftClass *> Aircraft;
GameType GameToPlay = GAME_NORMAL;
bool Debug_Cheat = false;
bool Debug_Flag = false;
bool IsV107 = false;
bool PlayerWins = false;
bool PlayerLoses = false;
int EndCountDown = 0;
int AreThingiesEnabled = 0;
int MPlayerTColors[MAX_PLAYERS];
unsigned char MPlayerID[MAX_PLAYERS];
HousesType MPlayerHouses[MAX_PLAYERS];
char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
char MPlayerName[MPLAYER_NAME_MAX];
int MPlayerMax = 0;
int MPlayerCount = 0;
int MPlayerUnitCount = 0;
int MPlayerObiWan = 0;
int MPlayerNumScores = 0;
int MPlayerWinner = 0;
int MPlayerCurGame = 0;
DynamicVectorClass<FactoryClass> Factories;
DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];
DynamicVectorClass<ObjectClass *> Logic;
MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
GameOptionsClass Options;
SpecialClass Special;
IPXManagerClass Ipx;
GraphicBufferClass HiddenPage;
unsigned char const RemapRed[256] = {0};
unsigned char const RemapLtBlue[256] = {0};
unsigned char const RemapGreen[256] = {0};
unsigned char const RemapGold[256] = {0};
unsigned char const RemapBlue[256] = {0};
unsigned char const RemapOrange[256] = {0};
BaseClass Base;
MessagesClass Messages;
DynamicVectorClass<AnimClass *> Anims;
DynamicVectorClass<BulletClass *> Bullets;

HouseTypeClass HouseTypes[HOUSE_COUNT];
BuildingTypeClass BuildingTypes[STRUCT_COUNT];
TFixedIHeapClass<UnitTypeClass> UnitTypes;
TFixedIHeapClass<InfantryTypeClass> InfantryTypes;
AircraftTypeClass AircraftTypes[AIRCRAFT_COUNT];
DynamicVectorClass<TeamTypeClass *> TeamTypes;
OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

SuperClass::SuperClass(int recharge, VoxType charging, VoxType ready, VoxType impatient, VoxType suspend)
	: IsPresent(0), IsOneTime(0), IsReady(0), IsSuspended(0), OldStage(0), SuspendTime(0),
	  VoxRecharge(VOX_NONE), VoxCharging(charging), VoxImpatient(impatient), VoxSuspend(suspend), RechargeTime(recharge) {}
bool SuperClass::Suspend(bool on) { IsSuspended = on ? 1 : 0; return(on); }
bool SuperClass::Enable(bool onetime, bool player, bool quiet) { (void)onetime; (void)player; (void)quiet; IsPresent = 1; return(true); }
void SuperClass::Forced_Charge(bool player) { (void)player; }
bool SuperClass::AI(bool player) { (void)player; return(false); }
bool SuperClass::Remove(bool forced) { (void)forced; IsPresent = 0; return(false); }
void SuperClass::Impatient_Click(void) const {}
int SuperClass::Anim_Stage(void) const { return(0); }
bool SuperClass::Discharged(bool player) { (void)player; return(false); }

CreditClass::CreditClass(void) : Credits(0), Current(0), IsToRedraw(0), IsUp(0), IsAudible(0), Countdown(0) {}
void CreditClass::Update(bool forced, bool redraw) { (void)forced; (void)redraw; }
void CreditClass::Graphic_Logic(bool forced) { (void)forced; }
void CreditClass::AI(bool forced, HouseClass *player_ptr, bool logic_only) { (void)forced; (void)player_ptr; (void)logic_only; }

int CCINIClass::Get_Int(char const * section, char const * key, int def) { (void)section; (void)key; return(def); }
bool CCINIClass::Get_Bool(char const * section, char const * key, bool def) { (void)section; (void)key; return(def); }
char const * CCINIClass::Get_String(char const * section, char const * key, char const * def) { (void)section; (void)key; return(def); }
void CCINIClass::Put_Int(char const * section, char const * key, int value) { (void)section; (void)key; (void)value; }
void CCINIClass::Put_Bool(char const * section, char const * key, bool value) { (void)section; (void)key; (void)value; }
void CCINIClass::Put_String(char const * section, char const * key, char const * value) { (void)section; (void)key; (void)value; }

void MonoClass::Print(char const * fmt, ...) { (void)fmt; }

int FacingClass::Rotation_Adjust(int rate) { (void)rate; return(0); }

COORDINATE ObjectClass::Center_Coord(void) const { return(Coord); }

void MissionClass::Assign_Mission(MissionType mission) { Mission = mission; }




void BuildingClass::Wall_Update(void) {}

bool FactoryClass::Abandon(void) { IsActive = 0; return(false); }
bool FactoryClass::Completed(void) { return(false); }
bool FactoryClass::Has_Completed(void) { return(false); }
bool FactoryClass::Set(TechnoTypeClass const & object, HouseClass & house) { (void)object; (void)&house; return(false); }
bool FactoryClass::Start(void) { IsActive = 1; return(false); }
bool FactoryClass::Suspend(void) { return(false); }
int FactoryClass::Completion(void) { return(0); }
TechnoClass * FactoryClass::Get_Object(void) const { return(Object); }
int FactoryClass::Get_Special_Item(void) const { return(SpecialItem); }
void FactoryClass::AI(void) {}
void FactoryClass::Set(TechnoClass & object) { Object = &object; }
int FactoryClass::Cost_Per_Tick(void) { return(0); }
void FactoryClass::Force_Complete(void) {}

void TeamClass::Remove(UnitClass * unit) { (void)unit; }
void TeamClass::Remove(InfantryClass * infantry) { (void)infantry; }
void TeamClass::Assign_Mission(MissionType mission, TARGET target) { (void)mission; (void)target; }

bool TriggerClass::Spring(HouseClass * house) { (void)house; return(false); }

bool TechnoTypeClass::Who_Can_Build_Me(HousesType house, bool must_have_frame, bool must_have_power) const { (void)house; (void)must_have_frame; (void)must_have_power; return(false); }

ObjectClass * BuildingTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
ObjectClass * UnitTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
ObjectClass * InfantryTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
ObjectClass * AircraftTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }

StructType BuildingTypeClass::From_Name(char const * name) { (void)name; return(STRUCT_NONE); }
UnitType UnitTypeClass::From_Name(char const * name) { (void)name; return((UnitType)-1); }
InfantryType InfantryTypeClass::From_Name(char const * name) { (void)name; return((InfantryType)-1); }
AircraftType AircraftTypeClass::From_Name(char const * name) { (void)name; return((AircraftType)-1); }
OverlayType OverlayTypeClass::From_Name(char const * name) { (void)name; return((OverlayType)-1); }
HousesType HouseTypeClass::From_Name(char const * name) { (void)name; return(HOUSE_NONE); }

TeamTypeClass * TeamTypeClass::As_Pointer(char *name) { (void)name; return(0); }
TeamClass * TeamTypeClass::Create_One_Of(void) const { return(0); }
void TeamTypeClass::Destroy_All_Of(void) const {}

void UnitTrackerClass::Increment_Unit_Total(int id, int total) { (void)id; (void)total; }
void UnitTrackerClass::Increment_Captured_Unit_Total(int id, int total) { (void)id; (void)total; }


int MapClass::Add(TechnoClass * techno, CELL cell, bool head) { (void)techno; (void)cell; (void)head; return(0); }
int MapClass::Add(TechnoClass * techno, COORDINATE coord, bool head) { (void)techno; (void)coord; (void)head; return(0); }
bool MapClass::In_Radar(void) const { return(false); }
bool MapClass::In_Radar(CELL cell) const { (void)cell; return(false); }
bool MapClass::In_Radar(COORDINATE coord) const { (void)coord; return(false); }
void MapClass::Flag_To_Redraw(bool redraw) { (void)redraw; }
void MapClass::Recalc(void) {}
bool MapClass::Radar_Activate(int houseid) { (void)houseid; return(false); }
void MapClass::Set_Cursor_Shape(int shape) { (void)shape; }
void MapClass::Set_Cursor_Pos(COORDINATE coord) { (void)coord; }
bool MapClass::Is_Radar_Active(void) const { return(false); }
bool MapClass::Is_Radar_Existing(void) const { return(false); }
bool MapClass::Is_Radar_Activating(void) const { return(false); }
void MapClass::Sell_Mode_Control(int mode) { (void)mode; }
void MapClass::Repair_Mode_Control(int mode) { (void)mode; }
void MapClass::Flag_Cell(CELL cell) { (void)cell; }
COORDINATE MapClass::Nearby_Location(COORDINATE coord, bool force) { (void)force; return(coord); }
bool MapClass::Legal_Placement(COORDINATE coord, TechnoTypeClass const * type) { (void)coord; (void)type; return(false); }
void MapClass::Recalculate_Placement_Distances(void) {}

COORDINATE Coord_Scatter(COORDINATE coord, int scatter, bool follow) { (void)scatter; (void)follow; return(coord); }
int Distance(COORDINATE from, COORDINATE to) { (void)from; (void)to; return(0); }
DirType Facing_Dir(int facing) { return((DirType)facing); }

void Speak(VoxType vox) { (void)vox; }
void Sound_Effect(int sound) { (void)sound; }
void Validate_Error(char const * name) { (void)name; }
int IRandom(int min, int max) { (void)min; (void)max; return(0); }
int Normalize_Delay(int delay) { return(delay); }
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal) { if (base == 0) return(cardinal); return((cardinal << 8) / base); }
int Bound(int value, int low, int high) { return(value < low ? low : (value > high ? high : value)); }
COORDINATE Nearby_Location(COORDINATE coord, bool force) { (void)force; return(coord); }
void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead) { (void)coord; (void)strength; (void)source; (void)warhead; }
short const * Coord_Spillage_List(COORDINATE coord, Rect const & rect, bool nocenter) { (void)coord; (void)rect; (void)nocenter; return(0); }
int MPlayerID_To_ColorIndex(int id) { (void)id; return(0); }
void Logic_Switch_Player_Context(HouseClass * house) { (void)house; }
void On_Message(char const * text, float x, long long y) { (void)text; (void)x; (void)y; }
void On_Ping(HouseClass const * house, COORDINATE coord) { (void)house; (void)coord; }
void On_Defeated_Message(char const * text, float timeout) { (void)text; (void)timeout; }
void Recalculate_Placement_Distances(void) {}
void Sidebar_Glyphx_Add(RTTIType type, int id, HouseClass * house) { (void)type; (void)id; (void)house; }
void Sidebar_Glyphx_Factory_Link(int factory, RTTIType type, int id, HouseClass * house) { (void)factory; (void)type; (void)id; (void)house; }
void Sidebar_Glyphx_Abandon_Production(RTTIType type, int factory, HouseClass * house) { (void)type; (void)factory; (void)house; }
bool Create_Air_Reinforcement(HouseClass * house, AircraftType aircraft, int strike, MissionType mission, TARGET target, TARGET dest) { (void)house; (void)aircraft; (void)strike; (void)mission; (void)target; (void)dest; return(false); }
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, HouseClass * source) { (void)house; (void)type; (void)source; return(false); }
char const * Get_SourceType(SourceType source) { (void)source; return(""); }
SourceType Source_From_Name(char const * name) { (void)name; return((SourceType)0); }
char const * Name_From_Source(SourceType source) { (void)source; return(""); }
int stricmp(char const * a, char const * b) { return(strcasecmp(a, b)); }
int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char * profile) { (void)section; (void)entry; (void)profile; return(def); }
char * WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * retbuffer, int retlen, char * profile) { (void)section; (void)entry; (void)profile; if (retbuffer && retlen > 0) { strncpy(retbuffer, def ? def : "", (size_t)retlen - 1); retbuffer[retlen - 1] = 0; } return(retbuffer); }
bool WWWritePrivateProfileInt(char const * section, char const * entry, int value, char * profile) { (void)section; (void)entry; (void)value; (void)profile; return(true); }
bool WWWritePrivateProfileString(char const * section, char const * entry, char const * string, char * profile) { (void)section; (void)entry; (void)string; (void)profile; return(true); }
void Text_Print(char const * string, int x, int y) { (void)string; (void)x; (void)y; }

TARGET ObjectClass::As_Target(void) const { return(Build_Target(KIND_CELL, Coord_Cell(Coord))); }
bool ObjectClass::Unlimbo(COORDINATE coord) { Coord = coord; IsInLimbo = 0; return(true); }
bool ObjectClass::Unlimbo(COORDINATE coord, DirType dir) { (void)dir; return(Unlimbo(coord)); }
void ObjectClass::Detach_This_From_All(TARGET target, bool all) { (void)target; (void)all; }


bool BuildingClass::Sell_Back(int flag) { (void)flag; return(false); }
int BuildingClass::Anti_Air(void) const { return(0); }
int BuildingClass::Anti_Armor(void) const { return(0); }
int BuildingClass::Anti_Infantry(void) const { return(0); }
bool BuildingClass::Mark(MarkType mark) { (void)mark; return(false); }
int BuildingClass::Value(void) const { return(0); }
bool BuildingClass::Commence(void) { return(false); }
bool BuildingClass::Passes_Proximity_Check(CELL cell) { (void)cell; return(false); }
void BuildingClass::Update_Specials(void) {}
void BuildingClass::Update_Buildables(void) {}


void BulletClass::Assign_Target(TARGET target) { TarCom = target; }
void AnimClass::Set_Owner(HousesType house) { OwnerHouse = house; }


void MapClass::Add(RTTIType type, int id) { (void)type; (void)id; }
void MapClass::Factory_Link(int factory, RTTIType type, int id) { (void)factory; (void)type; (void)id; }
void MapClass::Abandon_Production(RTTIType type, int factory) { (void)type; (void)factory; }
COORDINATE MapClass::Nearby_Location(CELL cell) { return(Cell_Coord(cell)); }
bool MapClass::Passes_Proximity_Check(TechnoTypeClass const * type, HousesType house, short const * list, CELL cell) { (void)type; (void)house; (void)list; (void)cell; return(false); }


TeamTypeClass const * TeamTypeClass::Suggested_New_Team(HouseClass * house, cnc_ulong uscan, cnc_ulong iscan, bool alertcheck) { (void)house; (void)uscan; (void)iscan; (void)alertcheck; return(0); }

int GameOptionsClass::Normalize_Delay(int delay) { return(delay); }
int IPXManagerClass::Num_Connections(void) { return(0); }
int IPXManagerClass::Connection_ID(int index) { (void)index; return(0); }
void IPXManagerClass::Delete_Connection(int id) { (void)id; }
void GraphicBufferClass::Clear(void) {}
BaseNodeClass * BaseClass::Next_Buildable(void) { return(0); }
void MessagesClass::Add_Message(char const * message, int color, int flags, int duration, int x, int y) { (void)message; (void)color; (void)flags; (void)duration; (void)x; (void)y; }

void Speak(VoxType vox, HouseClass * house, COORDINATE coord) { (void)vox; (void)house; (void)coord; }
char const * Text_String(int string) { (void)string; return(""); }
TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id) { (void)type; (void)id; return(0); }
bool Scan_Place_Object(ObjectClass * object, CELL cell) { (void)object; (void)cell; return(false); }
void Unselect_All(void) {}
bool Target_Legal(TARGET target) { (void)target; return(false); }
void On_Achievement_Event(HouseClass * house, char const * event, char const * value) { (void)house; (void)event; (void)value; }
TARGET As_Target(CELL cell) { return(Build_Target(KIND_CELL, cell)); }
TARGET As_Target(COORDINATE coord) { return(Build_Target(KIND_CELL, Coord_Cell(coord))); }
TechnoClass * As_Techno(TARGET target) { (void)target; return(0); }
UnitClass * As_Unit(TARGET target) { (void)target; return(0); }
CELL As_Cell(TARGET target) { (void)target; return(0); }

AnimClass::AnimClass(AnimType type, COORDINATE coord) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { (void)type; Coord = coord; RTTI = RTTI_ANIM; }
BulletClass::BulletClass(BulletType type) : Class(0), Payback(0), Altitude(0), Riser(0), TarCom(0) { (void)type; RTTI = RTTI_BULLET; }

bool TriggerClass::Spring(EventType event, HousesType house) { (void)event; (void)house; return(false); }
bool TriggerClass::Spring(EventType event, HousesType house, int value) { (void)event; (void)house; (void)value; return(false); }
void Speak(VoxType vox, HouseClass * house) { (void)vox; (void)house; }
void Sound_Effect(int sound, COORDINATE coord) { (void)sound; (void)coord; }

void MapClass::Set_Cursor_Shape(short const * list) { (void)list; }
void TeamClass::Remove(AircraftClass * aircraft) { (void)aircraft; }
void RegionClass::Adjust_Threat(int threat, bool negative) { Threat += negative ? -threat : threat; }
bool FactoryClass::Set(int const & type, HouseClass & house) { (void)type; (void)&house; return(false); }


// --- techno recorders (RA) ---
bool FormMove = false;
SpeedType FormSpeed = (SpeedType)0;
MPHType FormMaxSpeed = (MPHType)0;
TeamFormDataStruct TeamFormData[32];
GraphicBufferClass * LogicPage = 0;
int WindowList[8][8];
void const * LightningShapes = 0;
bool Debug_Unshroud = false;
bool Debug_Map = false;
bool AllowVoice = false;
int TargetScan = 0;
int SpecialDialog = 0;
int PlayingAgainstVersion = 0;
bool NewUnitsEnabled = false;
DynamicVectorClass<ObjectClass *> CurrentObject;
MissionControlEntry MissionControl[64];
RemapControlType ColorRemaps[PCOLOR_COUNT];
RemapControlType GreyScheme;
RemapControlType MetalScheme;
void const * DisplayClass::FadingRed = 0;
DisplayClass * DisplayClass::Instance(void) { static DisplayClass inst; return(&inst); }
DisplayClass * Display = 0;
TARGET TargetClass(TechnoClass * techno) { return(techno ? techno->As_Target() : TARGET_NONE); }
void Queue_Mission(TARGET target, MissionType mission, TARGET tarcom, TARGET destination, SpeedType speed, MPHType maxspeed) { (void)target; (void)mission; (void)tarcom; (void)destination; (void)speed; (void)maxspeed; }
void Queue_Mission(TARGET target, MissionType mission, TARGET tarcom, TARGET destination) { (void)target; (void)mission; (void)tarcom; (void)destination; }
void Disable_Uncompressed_Shapes(void) {}
void Enable_Uncompressed_Shapes(void) {}
bool Can_Enter_Cell(TechnoClass const * techno, CELL cell) { (void)techno; (void)cell; return(false); }
AnimType Combat_Anim(int damage, WarheadType warhead, LandType land) { (void)damage; (void)warhead; (void)land; return(ANIM_NONE); }
void Wide_Area_Damage(COORDINATE coord, int radius, int damage, TechnoClass * source, WarheadType warhead) { (void)coord; (void)radius; (void)damage; (void)source; (void)warhead; }
void CC_Draw_Pip(int x, int y, PipEnum pip) { (void)x; (void)y; (void)pip; }
void CC_Draw_Pip(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; }
bool Percent_Chance(int percent) { (void)percent; return(false); }
int Sim_Random_Pick(int min, int max) { (void)min; (void)max; return(0); }
DirType Desired_Facing8(int x1, int y1, int x2, int y2) { (void)x1; (void)y1; (void)x2; (void)y2; return((DirType)0); }
void Unselect_All_Players(void) {}
bool Is_Target_Object(TARGET target) { (void)target; return(false); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }
BuildingClass * As_Building(TARGET target) { (void)target; return(0); }
InfantryClass * As_Infantry(TARGET target) { (void)target; return(0); }
AircraftClass * As_Aircraft(TARGET target) { (void)target; return(0); }
VesselClass * As_Vessel(TARGET target) { (void)target; return(0); }
COORDINATE As_Coord(TARGET target) { (void)target; return(0); }
FacingType Dir_Facing(DirType dir) { return((FacingType)(((unsigned char)((int)dir+0x10)&0xFF)>>5)); }
bool Is_Target_Aircraft(TARGET target) { (void)target; return(false); }
bool Is_Target_Cell(TARGET target) { (void)target; return(false); }
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, unsigned char * remap) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; }
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; }
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; }
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, unsigned char * remap) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; }
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shadow; (void)rotation; (void)scale; }
void CC_Draw_Shape(TechnoClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shade; (void)rotation; (void)scale; }
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shadow; (void)rotation; (void)scale; }
void CC_Draw_Shape(TechnoClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, unsigned char shade, DirType rotation, int scale) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shade; (void)rotation; (void)scale; }
HouseClass * HouseClass::As_Pointer(HousesType house) { (void)house; return(PlayerPtr); }
HouseClass::operator HousesType(void) const { return(Class ? Class->House : HOUSE_NONE); }
bool HouseClass::Is_Ally(HouseClass const * house) const { (void)house; return(false); }
bool HouseClass::Is_Ally(TechnoClass const * techno) const { (void)techno; return(false); }
bool HouseClass::Is_Ally(ObjectClass const * object) const { (void)object; return(false); }
bool HouseClass::Is_Ally(HousesType house) const { (void)house; return(false); }
cnc_long HouseClass::Available_Money(void) const { return(0); }
void HouseClass::Spend_Money(unsigned money) { (void)money; }
ZoneType HouseClass::Which_Zone(TechnoClass const * techno) const { (void)techno; return(ZONE_NONE); }
void HouseClass::Tracking_Remove(TechnoClass * techno) { (void)techno; }
void HouseClass::Tracking_Add(TechnoClass * techno) { (void)techno; }
void const * HouseClass::Remap_Table(bool blushing, RemapType remap) const { (void)blushing; (void)remap; return(0); }
void const * HouseClass::Remap_Table(void) const { return(0); }
int HouseClass::Power_Fraction(void) const { return(0); }
int HouseClass::Get_Quantity(StructType btype) const { (void)btype; return(0); }
int HouseClass::Factory_Count(RTTIType type) const { (void)type; return(0); }
WeaponTypeClass * WeaponTypeClass::As_Pointer(WeaponType weapon) { (void)weapon; return(0); }
bool CCINIClass::Is_Present(char const * section) { (void)section; return(false); }
int CCINIClass::Get_Lepton(char const * section, char const * key, int def) { (void)section; (void)key; return(def); }
WeaponType CCINIClass::Get_WeaponType(char const * section, char const * key, WeaponType def) { (void)section; (void)key; return(def); }
ArmorType CCINIClass::Get_ArmorType(char const * section, char const * key, ArmorType def) { (void)section; (void)key; return(def); }
cnc_long CCINIClass::Get_Buildings(char const * section, char const * key, cnc_long def) { (void)section; (void)key; return(def); }
cnc_long CCINIClass::Get_Owners(char const * section, char const * key, cnc_long def) { (void)section; (void)key; return(def); }
char const * CCINIClass::Get_String(char const * section, char const * key, char const * def, char * buffer, int size) { (void)section; (void)key; if (buffer && size > 0) { strncpy(buffer, def ? def : "", (size_t)size - 1); buffer[size - 1] = 0; } return(buffer); }
int BuildingTypeClass::Width(void) const { return(0); }
int BuildingTypeClass::Height(void) const { return(0); }
void ObjectTypeClass::Dimensions(int & width, int & height) const { width = 0; height = 0; }
int ObjectTypeClass::Max_Pips(void) const { return(0); }
short const * ObjectTypeClass::Occupy_List(bool placement) const { (void)placement; static short const empty_list[] = {-1}; return(empty_list); }
short const * ObjectTypeClass::Overlap_List(void) const { static short const empty_list[] = {-1}; return(empty_list); }
ObjectTypeClass const & ObjectClass::Class_Of(void) const { static ObjectTypeClass inst; return(inst); }
fixed ObjectClass::Health_Ratio(void) const { return(fixed(0)); }
bool ObjectClass::Can_Capture(void) const { return(false); }
bool ObjectClass::Can_Player_Fire(void) const { return(false); }
bool ObjectClass::Can_Player_Move(void) const { return(false); }
COORDINATE ObjectClass::Target_Coord(void) const { return(Coord); }
COORDINATE ObjectClass::Docking_Coord(void) const { return(Coord); }
COORDINATE ObjectClass::Render_Coord(void) const { return(Coord); }
COORDINATE ObjectClass::Sort_Y(void) const { return(Coord); }
short const * ObjectClass::Occupy_List(bool standing) const { (void)standing; static short const empty_list[] = {-1}; return(empty_list); }
short const * ObjectClass::Overlap_List(bool redraw) const { (void)redraw; static short const empty_list[] = {-1}; return(empty_list); }
bool ObjectClass::Limbo(void) { IsInLimbo = 1; return(true); }
bool ObjectClass::Is_Selected_By_Player(void) const { return(IsSelected != 0); }
int ObjectClass::Weapon_Range(int which) const { (void)which; return(0); }
int ObjectClass::Can_Enter_Cell(CELL cell) const { (void)cell; return(0); }
int ObjectClass::Distance(TechnoClass const * target) const { (void)target; return(0); }
int ObjectClass::Distance(ObjectClass const * target) const { (void)target; return(0); }
int ObjectClass::Distance(COORDINATE coord) const { (void)coord; return(0); }
LayerType ObjectClass::In_Which_Layer(void) const { return(LAYER_GROUND); }
void ObjectClass::Detach_All(bool all) { (void)all; }
void ObjectClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }
void ObjectClass::Scatter(COORDINATE where, bool force) { (void)where; (void)force; }
ResultType ObjectClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced) { (void)damage; (void)distance; (void)warhead; (void)source; (void)forced; return(RESULT_NONE); }
void MissionClass::Set_Mission(MissionType mission) { Mission = mission; }
MissionType MissionClass::Get_Mission(void) const { return(Mission); }
bool MissionClass::Commence(void) { return(false); }
void MissionClass::AI(void) {}
RadioMessageType RadioClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param) { (void)from; (void)param; LastMessage = message; return(RADIO_ROGER); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, cnc_long & param, RadioClass * to) { (void)param; (void)to; return(Transmit_Message(message)); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, RadioClass * to) { (void)to; return(Transmit_Message(message)); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message) { (void)message; return(RADIO_ROGER); }
bool RadioClass::Limbo(void) { return(ObjectClass::Limbo()); }
bool RadioClass::Revealed(HouseClass * house) { (void)house; return(false); }
bool RadioClass::Mark(MarkType mark) { (void)mark; return(false); }
void RadioClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
bool RadioClass::Select(bool allow_mixed) { (void)allow_mixed; return(false); }
void RadioClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { (void)mission; (void)tarcom; (void)navcom; }
bool RadioClass::Restore_Mission(void) { return(false); }
void RadioClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
unsigned int FlasherClass::Get_Flashing_Flags(void) const { return(0); }
bool FlasherClass::Process(void) { return(false); }
FootClass * CargoClass::Attached_Object(void) const { return(CargoHold); }
FootClass * CargoClass::Detach_Object(void) { FootClass * obj = CargoHold; CargoHold = 0; Quantity = 0; return(obj); }
void CargoClass::Attach(FootClass * object) { CargoHold = object; Quantity = object ? 1 : 0; }
void DoorClass::AI(void) {}
int DoorClass::Door_Stage(void) const { return(0); }
bool DoorClass::Open_Door(int rate, int stages) { (void)rate; (void)stages; State = IS_OPEN; return(true); }
bool DoorClass::Close_Door(int rate, int stages) { (void)rate; (void)stages; State = IS_CLOSED; return(true); }
bool DoorClass::Is_Ready_To_Open(void) const { return(false); }
void MonoClass::Printf(char const * fmt, ...) { (void)fmt; }
void MonoClass::Set_Cursor(int x, int y) { (void)x; (void)y; }
void MonoClass::Fill_Attrib(int x, int y, int width, int height, int attrib) { (void)x; (void)y; (void)width; (void)height; (void)attrib; }
void MapClass::Sight_From(CELL cell, int range, HouseClass * house, bool friendly) { (void)cell; (void)range; (void)house; (void)friendly; }
bool MapClass::Coord_To_Pixel(COORDINATE coord, int & x, int & y) const { (void)coord; x = 0; y = 0; return(false); }
void MapClass::AI(void) {}
void MapClass::AI(KeyNumType input, int dummy1, int dummy2) { (void)input; (void)dummy1; (void)dummy2; }
bool MapClass::Is_Player_Names(void) const { return(false); }
char const * MapClass::Player_Names(int index) const { (void)index; return(""); }
COORDINATE MapClass::Nearby_Location(CELL cell, SpeedType speed, int zone, MZoneType mzone, bool force, int locationmod) { (void)speed; (void)zone; (void)mzone; (void)force; (void)locationmod; return(Cell_Coord(cell)); }
void RadarClass::Flag_To_Redraw(bool redraw) { (void)redraw; }
void BulletClass::AI(void) {}
BulletClass::BulletClass(BulletType type, TARGET target, TechnoClass * source, int damage, WarheadType warhead, int speed) : Class(0), Payback(source), TarCom(target) { (void)type; (void)damage; (void)warhead; (void)speed; RTTI = RTTI_BULLET; }
void AnimClass::Attach_To(TechnoClass * techno) { (void)techno; }
bool BuildingClass::Repair(bool forced) { (void)forced; return(false); }
int FootClass::Rescue_Mission(TARGET target) { (void)target; return(0); }
void TeamClass::Suspend_Teams(int priority, HouseClass * house) { (void)priority; (void)house; }
void UnitTrackerClass::Increment_Unit_Total(int id) { (void)id; }
void UnitTrackerClass::Increment_Captured_Unit_Total(int id) { (void)id; }
bool TriggerClass::Spring(TEventType event, ObjectClass * object) { (void)event; (void)object; return(false); }

// fixed point (FIXED.CPP narrowed)
const fixed fixed::_1_2(1, 2);
const fixed fixed::_1_3(1, 3);
const fixed fixed::_1_4(1, 4);
const fixed fixed::_3_4(3, 4);
const fixed fixed::_2_3(2, 3);
fixed::fixed(int numerator, int denominator) { if (denominator == 0) Data.Raw = 0U; else Data.Raw = (unsigned int)(((unsigned __int64)numerator * PRECISION) / denominator); }
fixed::fixed(char const * ascii) { (void)ascii; Data.Raw = 0U; }
int fixed::To_ASCII(char * buffer, int maxlen) const { (void)maxlen; if (buffer) buffer[0] = 0; return(0); }
char const * fixed::As_ASCII(void) const { return(""); }
void const * ObjectTypeClass::SelectShapes = 0;
void const * ObjectTypeClass::PipShapes = 0;
int UnitBuildPenalty = 0;
bool DLL_Export_Get_Input_Key_State(KeyNumType key) { (void)key; return(false); }
void TechnoClass::Code_Pointers(void) {}
void TechnoClass::Decode_Pointers(void) {}
AbstractTypeClass::AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini) : RTTI(rtti), ID(id), FullName(name) { strncpy(IniName, ini ? ini : "", sizeof(IniName)-1); IniName[sizeof(IniName)-1] = 0; }
ObjectTypeClass::ObjectTypeClass(RTTIType rtti, int id, bool is_sentient, bool is_stealthy, bool is_selectable, bool is_legal_target, bool is_insignificant, bool is_immune, bool is_footprint, int fullname, char const * name) : AbstractTypeClass(rtti, id, fullname, name), IsCrushable(0), IsStealthy(is_stealthy), IsSelectable(is_selectable), IsLegalTarget(is_legal_target), IsInsignificant(is_insignificant), IsImmune(is_immune), IsFlammable(0), IsSentient(is_sentient), IsFootprint(is_footprint), Armor(ARMOR_NONE), MaxStrength(0), ImageData(0), DimensionData(0), RadarIcon(0) { GraphicName[0] = 0; }

/* ---- RA unit recorders/globals (second TU, not translated) ---- */
GroundTypeRecorder Ground;
bool GameActive = true;
bool PendingTimeQuake = false;
TARGET TimeQuakeCenter = 0;
int QuakeDelay = 0;
fixed ChronoTankDuration;
void Shake_The_Screen(int intensity, COORDINATE coord) { (void)intensity; (void)coord; };
void * Get_Image_Data(void const * shapefile, int shapenum) { (void)shapefile; (void)shapenum; return(0); };
int Get_Build_Frame_Height(void const * shapefile, int shapenum) { (void)shapefile; (void)shapenum; return(0); };
short const * Coord_Spillage_List(COORDINATE coord, int radius) { (void)coord; (void)radius; return(0); };
void const * MFCD::Retrieve(char const * name) { (void)name; return(0); };
TechnoClass * TechnoClass::As_Techno(TARGET target, bool check_active) { (void)check_active; return(::As_Techno(target)); };
BuildingClass * TechnoClass::As_Building(TARGET target, bool check_active) { (void)target; (void)check_active; return(0); };
void TechnoClass::Unselect(void) {};
void HouseClass::Harvested(unsigned tiberium) { (void)tiberium; };
bool HouseClass::Flag_Attach(CELL cell, bool set_home) { (void)cell; (void)set_home; return(false); };
bool HouseClass::Flag_Attach(UnitClass * object, bool set_home) { (void)object; (void)set_home; return(false); };
bool HouseClass::Flag_Remove(TARGET target, bool set_home) { (void)target; (void)set_home; return(false); };
bool HouseClass::Flag_To_Die(void) { return(false); };
void HouseClass::Check_Pertinent_Structures(void) {};
ThreatType WeaponTypeClass::Allowed_Threats(void) const { return(THREAT_NORMAL); };
void MapClass::Constrained_Look(COORDINATE coord, LEPTON distance, HouseClass * house) { (void)coord; (void)distance; (void)house; };
bool MapClass::Jam_Cell(CELL cell, HouseClass * house) { (void)cell; (void)house; return(false); };
bool MapClass::UnJam_Cell(CELL cell, HouseClass * house) { (void)cell; (void)house; return(false); };
void MapClass::Map_Cell(CELL cell, HouseClass * house) { (void)cell; (void)house; };
bool ObjectClass::Mark(MarkType mark) { (void)mark; return(false); };
void ObjectClass::Record_The_Kill(TechnoClass * source) { (void)source; };
char const * MissionClass::Mission_Name(MissionType order) { (void)order; return(""); };
MissionType MissionClass::Mission_From_Name(char const * name) { (void)name; return(MISSION_NONE); };
bool BuildingTypeClass::Flush_For_Placement(CELL cell, HouseClass * house) const { (void)cell; (void)house; return(false); };
int CCINIClass::Entry_Count(char const * section) { (void)section; return(0); };
char const * CCINIClass::Get_Entry(char const * section, int index) { (void)section; (void)index; return(""); };
void CCINIClass::Clear(char const * section) { (void)section; };
const int UnitTypeClass::Harvester_Load_List[9] = {0};
const int UnitTypeClass::Harvester_Dump_List[22] = {0};
const int UnitTypeClass::Harvester_Load_Count = 0;
void UnitTypeClass::Turret_Adjust(DirType dir, int & x, int & y) const { (void)dir; (void)x; (void)y; };
bool BuildingClass::operator==(StructType type) const { return(Class && Class->Type == type); };
bool BuildingClass::operator!=(StructType type) const { return(!(*this == type)); };
BuildingClass::BuildingClass(StructType type, HousesType house) : TechnoClass(RTTI_BUILDING, 0, house), Class(0), Factory(0), ActLike(HOUSE_NONE), BState(0), QueueBState(0), WhoLastHurtMe(HOUSE_NONE), WhomToRepay(0), LastStrength(0) { (void)type; RTTI = RTTI_BUILDING; };
COORDINATE BuildingClass::Nearby_Location(TechnoClass * techno) const { (void)techno; return(Coord); };
bool BuildingClass::Unlimbo(COORDINATE coord) { (void)coord; return(false); };

void On_Special_Weapon_Targetting(HouseClass * house, bool mode) { (void)house; (void)mode; };
void * Get_Image_Data(void) { return(0); };
int Get_Build_Frame_Height(void const * shapefile) { (void)shapefile; return(0); };
void CC_Draw_Shape(ObjectClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow, DirType rotation, int scale, HousesType house) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shadow; (void)rotation; (void)scale; (void)house; };
TriggerClass * Find_Or_Make(TriggerTypeClass * type) { (void)type; return(0); };
TriggerTypeClass * TriggerTypeClass::From_Name(char const * name) { (void)name; return(0); };
SmudgeTypeClass const & SmudgeTypeClass::As_Reference(SmudgeType type) { static SmudgeTypeClass inst; (void)type; return(inst); };
int AbstractClass::Distance(AbstractClass const * other) const { (void)other; return(0); };

BuildingClass::operator StructType(void) const { return(Class ? Class->Type : STRUCT_NONE); };
int ObjectClass::Distance(AbstractClass const * other) const { (void)other; return(0); };

/* ---- RA unit harness constructors (second TU, not translated) ---- */
TechnoClass::TechnoClass(RTTIType rtti, int id, HousesType house) : RadioClass(rtti, id) { RTTI = rtti; Id = id; ID = id; static HouseClass stub_houses[HOUSE_COUNT]; if (house >= 0 && house < HOUSE_COUNT) House = &stub_houses[(int)house]; }
FootClass::FootClass(RTTIType rtti, int id, HousesType house) : TechnoClass(rtti, id, house) {}
DriveClass::DriveClass(RTTIType rtti, int id, HousesType house) : FootClass(rtti, id, house) {}
HousesType TechnoClass::Owner(void) const { return(HOUSE_NONE); }
InfantryType TechnoClass::Crew_Type(void) const { return((InfantryType)0); }
bool Is_Legacy_Render_Enabled(void) { return(false); }

/* ---- RA unit recorder definitions (second TU, not translated) ---- */
int const TechnoClass::BodyShape[32] = {0};
COORDINATE Coord_Cell(CELL cell) { unsigned x = ((unsigned)cell) & 0x3F; unsigned y = (((unsigned)cell) >> 6) & 0x3F; return((COORDINATE)((x << 16) | y)); }
COORDINATE (*Coord_Cell_anchor)(CELL) = &Coord_Cell;
void Logic_Switch_Player_Context(ObjectClass *object) { (void)object; }
void DriveClass::AI(void) {}
void DriveClass::Assign_Destination(TARGET target) { (void)target; }
void DriveClass::Debug_Dump(MonoClass *mono) const { (void)mono; }
void DriveClass::Do_Turn(DirType dir) { (void)dir; }
bool DriveClass::Limbo(void) { IsInLimbo = 1; return(true); }
void DriveClass::Mark_Track(COORDINATE headto, MarkType type) { (void)headto; (void)type; }
void DriveClass::Per_Cell_Process(PCPType why) { (void)why; }
void DriveClass::Scatter(COORDINATE threat, bool forced, bool nokidding) { (void)threat; (void)forced; (void)nokidding; }
void FootClass::Active_Click_With(ActionType action, ObjectClass *object) { (void)action; (void)object; }
void FootClass::Active_Click_With(ActionType action, CELL cell) { (void)action; (void)cell; }
void FootClass::Approach_Target(void) {}
void FootClass::Assign_Destination(TARGET target) { (void)target; }
MoveType FootClass::Can_Enter_Cell(CELL cell, FacingType from) const { (void)cell; (void)from; return(MOVE_NO); }
void FootClass::Death_Announcement(TechnoClass const *source) const { (void)source; }
TARGET FootClass::Greatest_Threat(ThreatType threat) const { (void)threat; return(TARGET_NONE); }
void FootClass::Handle_Navigation_List(void) {}
bool FootClass::Is_Allowed_To_Leave_Map(void) const { return(false); }
bool FootClass::Mark(MarkType mark) { (void)mark; return(false); }
int FootClass::Mission_Enter(void) { return(0); }
int FootClass::Mission_Guard(void) { return(0); }
int FootClass::Mission_Guard_Area(void) { return(0); }
int FootClass::Mission_Hunt(void) { return(0); }
int FootClass::Mission_Move(void) { return(0); }
RadioMessageType FootClass::Receive_Message(RadioClass *from, RadioMessageType message, cnc_long &param) { (void)from; (void)param; LastMessage = message; return(RADIO_ROGER); }
bool FootClass::Start_Driver(COORDINATE &headto) { (void)headto; return(false); }
void FootClass::Stun(void) {}
ResultType FootClass::Take_Damage(int &damage, int distance, WarheadType warhead, TechnoClass *source, bool forced) { (void)damage; (void)distance; (void)warhead; (void)source; (void)forced; return(RESULT_NONE); }
bool FootClass::Unlimbo(COORDINATE coord, DirType dir) { (void)dir; Coord = coord; IsInLimbo = 0; return(true); }
void TechnoClass::Assign_Target(TARGET target) { (void)target; }
void TechnoClass::Base_Is_Attacked(TechnoClass const *enemy) { (void)enemy; }
FireErrorType TechnoClass::Can_Fire(TARGET target, int which) const { (void)target; (void)which; return(FIRE_ILLEGAL); }
bool TechnoClass::Can_Player_Fire(void) const { return(false); }
void TechnoClass::Do_Shimmer(void) {}
void TechnoClass::Do_Uncloak(void) {}
void TechnoClass::Draw_It(int x, int y, WindowNumberType window) const { (void)x; (void)y; (void)window; }
BuildingClass * TechnoClass::Find_Docking_Bay(StructType b, bool friendly) const { (void)b; (void)friendly; return(0); }
BulletClass * TechnoClass::Fire_At(TARGET target, int which) { (void)target; (void)which; return(0); }
DirType TechnoClass::Fire_Direction(void) const { return((DirType)0); }
bool TechnoClass::Is_Cloaked(ObjectClass const *object, bool check_invisible) const { (void)object; (void)check_invisible; return(false); }
bool TechnoClass::Is_Owned_By_Player(HouseClass *player) const { (void)player; return(false); }
bool TechnoClass::Is_Weapon_Equipped(void) const { return(false); }
void TechnoClass::Look(bool incremental) { (void)incremental; }
CELL TechnoClass::Nearby_Location(TechnoClass const *from, int locationmod) const { (void)from; (void)locationmod; return((CELL)Coord); }
void TechnoClass::Player_Assign_Mission(MissionType order, TARGET target, TARGET destination) { (void)order; (void)target; (void)destination; }
int TechnoClass::Rearm_Delay(bool second, int which) const { (void)second; (void)which; return(0); }
void TechnoClass::Record_The_Kill(TechnoClass *source) { (void)source; }
bool TechnoClass::Revealed(HouseClass *house) { (void)house; return(false); }
bool TechnoClass::Select(bool allow_mixed) { (void)allow_mixed; return(false); }
void TechnoClass::Techno_Draw_Object(void const *shapefile, int shapenum, int x, int y, WindowNumberType window, DirType rotation, int scale) const { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)rotation; (void)scale; }
TechnoTypeClass * TechnoClass::Techno_Type_Class(void) const { return((TechnoTypeClass *)StoredType); }
VisualType TechnoClass::Visual_Character(bool raw) const { (void)raw; return((VisualType)0); }
ActionType TechnoClass::What_Action(ObjectClass const *object) const { (void)object; return((ActionType)0); }
ActionType TechnoClass::What_Action(CELL cell) const { (void)cell; return((ActionType)0); }
int TechnoClass::What_Weapon_Should_I_Use(TARGET target) const { (void)target; return(0); }
bool TechnoTypeClass::Is_Two_Shooter(void) const { return(false); }
int TechnoTypeClass::Legal_Placement(CELL cell) const { (void)cell; return(0); }

COORDINATE const StoppingCoordAbs[5] = { 0x00800080L, 0x00400040L, 0x004000C0L, 0x00C00040L, 0x00C000C0L };

bool IsTanyaDead = false;
bool MPSuperWeaponDisable = false;
KeyboardClass * Keyboard = 0;
WarheadTypeClass const * WarheadTypeClass::As_Pointer(WarheadType warhead) { (void)warhead; static WarheadTypeClass dummy; return(&dummy); }
bool WeaponTypeClass::Is_Wall_Destroyer(void) const { return(false); }
void const * TechnoClass::Get_Image_Data(void) const { return(0); }
bool FootClass::Paradrop(COORDINATE coord) { (void)coord; return(false); }
int InfantryTypeClass::Full_Name(void) const { return(0); }
bool Is_Target_Unit(TARGET target) { (void)target; return(false); }
void HouseClass::Refund_Money(unsigned money) { (void)money; }
UnitClass::UnitClass(UnitType type, HousesType house) : DriveClass(RTTI_UNIT, 0, house), Class(0), Flagged(HOUSE_NONE) { (void)type; RTTI = RTTI_UNIT; };
bool UnitClass::operator==(UnitType type) const { return(Class && Class->Type == type); };
bool UnitClass::operator!=(UnitType type) const { return(!(*this == type)); };

void FootClass::AI(void) {}
bool FootClass::Basic_Path(void) { return(false); }
void FootClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
void FootClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
int FootClass::Mission_Attack(void) { return(0); }
void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { (void)mission; (void)tarcom; (void)navcom; }
void FootClass::Per_Cell_Process(PCPType why) { (void)why; }
void FootClass::Set_Speed(int speed) { (void)speed; }
bool FootClass::Stop_Driver(void) { return(false); }
int TechnoClass::Combat_Damage(int which) const { (void)which; return(0); }
COORDINATE TechnoClass::Fire_Coord(int which) const { (void)which; return(0); }
bool TechnoClass::Is_Ready_To_Random_Animate(void) const { return(false); }
bool TechnoClass::Mark(MarkType mark) { (void)mark; return(false); }
void TechnoClass::Renovate(void) {}
bool TechnoClass::Captured(HouseClass * newowner) { (void)newowner; return(false); }
void TechnoClass::Clicked_As_Target(HousesType house, int count) { (void)house; (void)count; }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced) { (void)damage; (void)distance; (void)warhead; (void)source; (void)forced; return(RESULT_NONE); }

/* --- cell lane recorders (added for REDALERT/CELL.CPP) --- */
bool Debug_Passable = false;
CELL CurrentCell = 0;
CELL const AdjacentCell[8] = { -64, -63, 1, 65, 64, 63, -1, -65 };
CELL Adjacent_Cell(CELL cell, FacingType dir) { return((CELL)(cell + AdjacentCell[(int)dir & 7])); }
int const GroundColor[LAND_COUNT] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };
int const SnowColor[LAND_COUNT] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };
int CrateShares[CRATE_COUNT] = { 0 };
int CrateData[CRATE_COUNT] = { 0 };
AnimType CrateAnims[CRATE_COUNT] = { ANIM_NONE };
TemplateTypeClass TemplateTypes[TEMPLATE_COUNT];
ChronalVortexClass ChronalVortex;
COORDINATE Coord_Scatter(COORDINATE coord, int scatter) { (void)scatter; return(coord); }
void Fancy_Text_Print(char const * text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag, ...) { (void)text; (void)x; (void)y; (void)fore; (void)back; (void)flag; }
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag, ...) { (void)text; (void)x; (void)y; (void)fore; (void)back; (void)flag; }
CellClass * MapClass::Ensure_Cells(void) { if (!Cells) Cells = new CellClass[4096]; return(Cells); }
CellClass & MapClass::operator[](CELL cell) { return(Ensure_Cells()[(unsigned short)cell]); }
CellClass const & MapClass::operator[](CELL cell) const { return(const_cast<MapClass *>(this)->Ensure_Cells()[(unsigned short)cell]); }
CellClass & MapClass::operator[](int cell) { return(Ensure_Cells()[cell]); }
CellClass const & MapClass::operator[](int cell) const { return(const_cast<MapClass *>(this)->Ensure_Cells()[cell]); }
CellClass & MapClass::operator[](COORDINATE coord) { return(Ensure_Cells()[(unsigned short)Coord_Cell(coord)]); }
CellClass const & MapClass::operator[](COORDINATE coord) const { return(const_cast<MapClass *>(this)->Ensure_Cells()[(unsigned short)Coord_Cell(coord)]); }
CELL MapClass::ID(CellClass const * cell) const { return(Cells ? (CELL)(cell - Cells) : (CELL)-1); }
CELL MapClass::Nearby_Location(CELL cell, SpeedType speed) { (void)speed; return(cell); }
void MapClass::Radar_Pixel(CELL cell) { (void)cell; }
int MapClass::Cell_Region(CELL cell) { (void)cell; return(0); }
void MapClass::Remove_Crate(CELL cell) { (void)cell; }
void MapClass::Zone_Reset(int flags) { (void)flags; }
void MapClass::Place_Random_Crate(void) {}
void MapClass::Shroud_The_Map(HouseClass * house) { (void)house; }
bool MapClass::In_View(CELL cell) { (void)cell; return(false); }
bool MapClass::Is_Cell_Flagged(CELL cell) { (void)cell; return(false); }
void GraphicBufferClass::Fill_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicBufferClass::Draw_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicBufferClass::Draw_Stamp(void const * shapefile, int shapenum, int x, int y, void const * fadingdata, WindowNumberType window) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)fadingdata; (void)window; }
void GraphicBufferClass::Remap(int x1, int y1, int x2, int y2, void const * remap) { (void)x1; (void)y1; (void)x2; (void)y2; (void)remap; }
TemplateTypeClass const & TemplateTypeClass::As_Reference(TemplateType type) { return(TemplateTypes[(unsigned short)type]); }
LandType TemplateTypeClass::Land_Type(int icon) const { (void)icon; return(Land); }
void SmudgeTypeClass::Draw_It(int x, int y, int frame) const { (void)x; (void)y; (void)frame; }
void OverlayTypeClass::Draw_It(int x, int y, int frame) const { (void)x; (void)y; (void)frame; }
ObjectClass * OverlayTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
void OverlayTypeClass::Create_And_Place(CELL cell) const { (void)cell; }
void ChronalVortexClass::Appear(COORDINATE coordinate) { Position = coordinate; Active = true; }
void ChronalVortexClass::Set_Target(ObjectClass * target) { (void)target; }

TheaterType LastTheater = THEATER_TEMPERATE;
bool Debug_Icon = false;
bool Debug_Threat = false;
int FontXSpacing = 0;
bool IsTheaterShape = false;
int CellCount = 0;
bool ObjectClass::Revealed(HouseClass * house) { (void)house; return(false); }

void const * DisplayClass::UnitShadow = 0;
void const * DisplayClass::TransIconset = 0;
void ObjectClass::Draw_It(int x, int y, WindowNumberType window) { (void)x; (void)y; (void)window; }
void Detach_This_From_All(TARGET target, bool all) { (void)target; (void)all; }
void HouseClass::Adjust_Threat(int region, int threat_value) { (void)region; (void)threat_value; }
ScoreClass Score;

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remap, void const * shadow) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shadow; }
int HouseClass::QuantityU(int index) const { (void)index; return(0); }
int HouseClass::QuantityI(int index) const { (void)index; return(0); }
int HouseClass::QuantityA(int index) const { (void)index; return(0); }
int HouseClass::QuantityV(int index) const { (void)index; return(0); }
int HouseClass::QuantityB(int index) const { (void)index; return(0); }
bool TimeQuake = false;
bool InfantryTypeClass::Create_And_Place(CELL cell, HousesType house) const { (void)cell; (void)house; return(false); }
DisplayClass::LayerRecorder DisplayClass::Layer[8];
AnimClass::operator AnimType(void) const { return(Class ? Class->Type : ANIM_NONE); }
void ObjectClass::Do_Shimmer(void) {}
