// Recorder/config TU for the drive (RA) closure (based on footstub.cpp).
#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Recorder/config TU for the foot (RA) closure (based on technostub.cpp).
// The recorder definitions and global state for `house.cpp` -- the Tiberian
// Dawn copy. This translation unit is the harness's second TU and is not
// translated; the Rust side carries the same recorders in `lib.rs`.
#include "drivestub.h"
#include "techno.h"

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
UnitTypeClass UnitTypes[UNIT_COUNT];
InfantryTypeClass InfantryTypes[INFANTRY_COUNT];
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



bool UnitClass::Enter_Idle_Mode(void) { return(false); }
bool UnitClass::Exit_Object(void) { return(false); }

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

bool CellClass::Flag_Place(HousesType house) { (void)house; return(false); }
bool CellClass::Flag_Remove(void) { return(false); }
void CellClass::Flag_Update(void) {}
void CellClass::Flag_Create(void) {}
void CellClass::Flag_Destroy(void) {}
TechnoClass * CellClass::Cell_Techno(void) const { return((TechnoClass *)OccupierPtr); }
BuildingClass * CellClass::Cell_Building(void) const { return((BuildingClass *)OccupierPtr); }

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
DirType Direction(COORDINATE from, COORDINATE to) { (void)from; (void)to; return((DirType)0); }
DirType Facing_Dir(int facing) { return((DirType)facing); }

void Sound_Effect(int sound) { (void)sound; }
void Validate_Error(char const * name) { (void)name; }
int Normalize_Delay(int delay) { return(delay); }
unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal) { if (base == 0) return(cardinal); return((cardinal << 8) / base); }
int Bound(int value, int low, int high) { return(value < low ? low : (value > high ? high : value)); }
COORDINATE Nearby_Location(COORDINATE coord, bool force) { (void)force; return(coord); }
int Explosion_Damage(COORDINATE coord, int damage, HouseClass * source, WarheadType warhead) { (void)coord; (void)damage; (void)source; (void)warhead; return(0); }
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
int BuildingClass::Health_Ratio(void) const { return(0); }
bool BuildingClass::Passes_Proximity_Check(CELL cell) { (void)cell; return(false); }
void BuildingClass::Update_Specials(void) {}
void BuildingClass::Update_Buildables(void) {}

bool UnitClass::Mark(MarkType mark) { (void)mark; return(false); }
bool UnitClass::Flag_Attach(HousesType house) { (void)house; return(false); }
bool UnitClass::Flag_Remove(void) { return(false); }

void BulletClass::Assign_Target(TARGET target) { TarCom = target; }
void AnimClass::Set_Owner(HousesType house) { OwnerHouse = house; }

void CellClass::Wall_Update(void) {}
CellClass * CellClass::Adjacent_Cell(FacingType facing) { (void)facing; return(this); }
void CellClass::Redraw_Objects(void) {}
void CellClass::Recalc_Attributes(void) {}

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

char const * Text_String(int string) { (void)string; return(""); }
TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id) { (void)type; (void)id; return(0); }
bool Scan_Place_Object(ObjectClass * object, CELL cell) { (void)object; (void)cell; return(false); }
void Unselect_All(void) {}
void On_Achievement_Event(HouseClass * house, char const * event, char const * value) { (void)house; (void)event; (void)value; }
UnitClass * As_Unit(TARGET target) { (void)target; return(0); }

UnitClass::UnitClass(UnitType type, HousesType house) : Flagged(house), TiberiumUnloadRefinery(0) { (void)type; RTTI = RTTI_UNIT; }
AnimClass::AnimClass(AnimType type, COORDINATE coord) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { (void)type; Coord = coord; RTTI = RTTI_ANIM; }
BulletClass::BulletClass(BulletType type) : Class(0), Payback(0), Altitude(0), Riser(0), TarCom(0) { (void)type; RTTI = RTTI_BULLET; }

bool TriggerClass::Spring(EventType event, HousesType house) { (void)event; (void)house; return(false); }
bool TriggerClass::Spring(EventType event, HousesType house, int value) { (void)event; (void)house; (void)value; return(false); }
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
GraphicViewPortClass * LogicPage = 0;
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
ColorRemapEntry ColorRemaps[16];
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
void Unselect_All_Players(void) {}
bool Is_Target_Object(TARGET target) { (void)target; return(false); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }
BuildingClass * As_Building(TARGET target) { (void)target; return(0); }
InfantryClass * As_Infantry(TARGET target) { (void)target; return(0); }
AircraftClass * As_Aircraft(TARGET target) { (void)target; return(0); }
VesselClass * As_Vessel(TARGET target) { (void)target; return(0); }
FacingType Dir_Facing(DirType dir) { return((FacingType)(((int)dir >> 5) & 7)); }
FacingType Dir_Facing(int facing) { return((FacingType)(facing & 7)); }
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
ObjectTypeClass const & ObjectClass::Class_Of(void) const { static ObjectTypeClass inst; return(StoredType ? *StoredType : inst); }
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
bool CellClass::Is_Clear_To_Move(SpeedType speed, bool zone_check, bool vehicle_check, int passable, MZoneType mzone) const { (void)speed; (void)zone_check; (void)vehicle_check; (void)passable; (void)mzone; return(false); }
bool CellClass::Is_Clear_To_Move(SpeedType speed, bool zone_check, bool vehicle_check) const { (void)speed; (void)zone_check; (void)vehicle_check; return(false); }
bool CellClass::Is_Clear_To_Build(SpeedType speed) const { (void)speed; return(false); }
bool CellClass::Is_Mapped(HouseClass * house) const { (void)house; return(false); }
bool CellClass::Is_Visible(HouseClass * house) const { (void)house; return(false); }
void CellClass::Redraw_Objects(bool forced) { (void)forced; }
ObjectClass * CellClass::Cell_Occupier(void) const { return(OccupierPtr); }
void MapClass::Sight_From(CELL cell, int range, HouseClass * house, bool friendly) { (void)cell; (void)range; (void)house; (void)friendly; }
void MapClass::Coord_To_Pixel(COORDINATE coord, int & x, int & y) const { x = (int)coord; y = 0; }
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
fixed::fixed(int numerator, int denominator) { if (denominator == 0) Data.Raw = 0U; else Data.Raw = (unsigned int)(((unsigned long long)numerator * PRECISION) / denominator); }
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

/* ---- foot (RA) recorders ------------------------------------------------ */
bool SpecialFlag = false;
int MapTriggerID = 0;
DynamicVectorClass<TriggerClass *> MapTriggers;
FootOutList OutList;

struct CNC_Drive_Record {
	int HouseRefund_Calls;
	int HouseRefund_LastMoney;
	int MapPickUp_Calls;
	int MapPickUp_LastCell;
	int MapPickUp_LastObjNonNull;
	int MapPlaceDown_Calls;
	int MapPlaceDown_LastCell;
	int MapPlaceDown_LastObjNonNull;
	int MapRefresh_Calls;
	int MapRefresh_LastCell;
	int MapRefresh_ListNonNull;
	int MapPixelCoord_Return;
	int MapPixelCoord_Calls;
	int MapPixelCoord_LastX;
	int MapPixelCoord_LastY;
	int GoodieCheck_Calls;
	int GoodieCheck_LastObjNonNull;
	int GoodieCheck_LastSteel;
	int GoodieCheck_Return;
	int GetTrigger_Calls;
	int GetTrigger_ReturnNonNull;
	int TriggerSpring_Calls;
	int TriggerSpring_LastEvent;
	int TriggerSpring_LastCell;
	int TriggerSpring_LastObjNonNull;
	int TriggerSpring_Return;
	int TeamRemove_Calls;
	int TeamRemove_LastObjNonNull;
	int TeamTookDamage_Calls;
	int TeamTookDamage_LastObjNonNull;
	int TeamTookDamage_LastResult;
	int TeamTookDamage_LastSourceNonNull;
	int TechnoLimbo_Calls;
	int TechnoLimbo_Return;
	int TechnoCanDemolish_Calls;
	int TechnoCanDemolish_Return;
	int TechnoDeleteThis_Calls;
	int SetMission_Calls;
	int SetMission_Last;
	int IRandom_Calls;
	int IRandom_LastMin;
	int IRandom_LastMax;
	int IRandom_Return;
	int MouseX_Calls;
	int MouseX_Return;
	int MouseY_Calls;
	int MouseY_Return;
	int OutListAdd_Calls;
	int OutListAdd_LastType;
	int OutListAdd_LastHouse;
	int OutListAdd_LastCoord;
	cnc_long OutListAdd_LastData;
	int OverlapList_Calls;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int Speak_LastHouseNonNull;
	int Speak_LastCoord;
	int AsTargetCell_Calls;
	int AsTargetCell_Last;
	int AsTargetCoord_Calls;
	int AsTargetCoord_Last;
	int AsTechno_Calls;
	int AsTechno_Last;
	int AsCoord_Calls;
	int AsCoord_Last;
	int AsCell_Calls;
	int AsCell_Last;
	int Nearby_Calls;
	int Calculated_Calls;
};

static CNC_Drive_Record Record = {0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,1,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0};

extern "C" {
const CNC_Drive_Record *CNC_Drive_Record_Get(void) { return &Record; }
void CNC_Drive_Record_Reset(void) {
	CNC_Drive_Record fresh = {0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,1,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0};
	Record = fresh;
}
void CNC_Drive_Set_Frame(cnc_long v) { Frame = v; }
void CNC_Drive_Set_SpecialFlag(int v) { SpecialFlag = v != 0; }
void CNC_Drive_Set_TargetLegal_Return(int v) { Record.TargetLegal_Return = v; }
void CNC_Drive_Set_GoodieCheck_Return(int v) { Record.GoodieCheck_Return = v; }
void CNC_Drive_Set_IRandom_Return(int v) { Record.IRandom_Return = v; }
void CNC_Drive_Set_TechnoLimbo_Return(int v) { Record.TechnoLimbo_Return = v; }
void CNC_Drive_Set_TechnoCanDemolish_Return(int v) { Record.TechnoCanDemolish_Return = v; }
void CNC_Drive_Set_MouseX_Return(int v) { Record.MouseX_Return = v; }
void CNC_Drive_Set_MouseY_Return(int v) { Record.MouseY_Return = v; }
void CNC_Drive_Set_PlayerPtr(void *ptr) { PlayerPtr = (HouseClass *)ptr; }
void CNC_Drive_Set_ScenarioInit(int v) { ScenarioInit = v; }
}

TechnoClass::TechnoClass(RTTIType rtti, int id, HousesType house) : RadioClass(rtti, id)
{
	House = HouseClass::As_Pointer(house);
	ArchiveTarget = TARGET_NONE;
	TarCom = TARGET_NONE;
	SuspendedTarCom = TARGET_NONE;
	/* NavCom/SuspendedNavCom are FootClass members (FOOT.H), initialized by
	** the FootClass constructor in foot.cpp; TechnoClass has no such fields
	** (TECHNO.H declares only TarCom/SuspendedTarCom here). */
}
void HouseClass::Refund_Money(unsigned money)
{
	Record.HouseRefund_Calls++;
	Record.HouseRefund_LastMoney = (int)money;
}
void MapClass::Pick_Up(CELL cell, ObjectClass * object)
{
	Record.MapPickUp_Calls++;
	Record.MapPickUp_LastCell = (int)cell;
	Record.MapPickUp_LastObjNonNull = object != 0;
}
void MapClass::Place_Down(CELL cell, ObjectClass * object)
{
	Record.MapPlaceDown_Calls++;
	Record.MapPlaceDown_LastCell = (int)cell;
	Record.MapPlaceDown_LastObjNonNull = object != 0;
}
void MapClass::Refresh_Cells(CELL cell, short const * list)
{
	Record.MapRefresh_Calls++;
	Record.MapRefresh_LastCell = (int)cell;
	Record.MapRefresh_ListNonNull = list != 0;
}
COORDINATE MapClass::Pixel_To_Coord(int x, int y)
{
	Record.MapPixelCoord_Calls++;
	Record.MapPixelCoord_LastX = x;
	Record.MapPixelCoord_LastY = y;
	return (COORDINATE)Record.MapPixelCoord_Return;
}
CELL MapClass::Nearby_Location(CELL cell, SpeedType speed, int zone, MZoneType mzone)
{
	(void)speed; (void)zone; (void)mzone;
	Record.Nearby_Calls++;
	return cell;
}
CELL MapClass::Nearby_Location(CELL cell, SpeedType speed)
{
	(void)speed;
	Record.Nearby_Calls++;
	return cell;
}
CELL MapClass::Calculated_Cell(SourceType edge, int origin, CELL src, SpeedType speed)
{
	(void)edge; (void)origin; (void)speed;
	Record.Calculated_Calls++;
	return src;
}
bool CellClass::Goodie_Check(FootClass * object, bool check_steel)
{
	Record.GoodieCheck_Calls++;
	Record.GoodieCheck_LastObjNonNull = object != 0;
	Record.GoodieCheck_LastSteel = check_steel ? 1 : 0;
	return Record.GoodieCheck_Return != 0;
}
bool TriggerClass::Spring(TEventType event, ObjectClass * object, CELL cell)
{
	Record.TriggerSpring_Calls++;
	Record.TriggerSpring_LastEvent = (int)event;
	Record.TriggerSpring_LastCell = (int)cell;
	Record.TriggerSpring_LastObjNonNull = object != 0;
	return Record.TriggerSpring_Return != 0;
}
void TeamClass::Remove(FootClass * foot)
{
	Record.TeamRemove_Calls++;
	Record.TeamRemove_LastObjNonNull = foot != 0;
}
void TeamClass::Took_Damage(FootClass * obj, ResultType result, TechnoClass * source)
{
	Record.TeamTookDamage_Calls++;
	Record.TeamTookDamage_LastObjNonNull = obj != 0;
	Record.TeamTookDamage_LastResult = (int)result;
	Record.TeamTookDamage_LastSourceNonNull = source != 0;
}
bool TeamClass::Is_Leaving_Map(void) const { return(false); }
void TeamClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
bool TechnoClass::Limbo(void)
{
	Record.TechnoLimbo_Calls++;
	return Record.TechnoLimbo_Return != 0;
}
bool TechnoClass::Can_Demolish(void) const
{
	Record.TechnoCanDemolish_Calls++;
	return Record.TechnoCanDemolish_Return != 0;
}
void TechnoClass::Delete_This(void)
{
	Record.TechnoDeleteThis_Calls++;
}
void MissionClass::Set_Mission(MissionType mission)
{
	Record.SetMission_Calls++;
	Record.SetMission_Last = (int)mission;
	Mission = mission;
}
bool MissionClass::Is_Recruitable_Mission(MissionType mission)
{
	if (mission == MISSION_NONE) {
		return(true);
	}
	return(MissionControl[mission].IsRecruitable);
}
int IRandom(int min, int max)
{
	Record.IRandom_Calls++;
	Record.IRandom_LastMin = min;
	Record.IRandom_LastMax = max;
	return Record.IRandom_Return;
}
int Get_Mouse_X(void)
{
	Record.MouseX_Calls++;
	return Record.MouseX_Return;
}
int Get_Mouse_Y(void)
{
	Record.MouseY_Calls++;
	return Record.MouseY_Return;
}
void FootOutList::Add(EventClass const & event)
{
	Record.OutListAdd_Calls++;
	Record.OutListAdd_LastType = (int)event.Type;
	Record.OutListAdd_LastHouse = (int)event.House;
	Record.OutListAdd_LastCoord = (unsigned)event.Coord;
	Record.OutListAdd_LastData = event.Data;
}
bool Target_Legal(TARGET target)
{
	Record.TargetLegal_Calls++;
	Record.TargetLegal_Last = (int)target;
	return Record.TargetLegal_Return != 0;
}
void Speak(VoxType vox)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = 0;
	Record.Speak_LastCoord = 0;
}
void Speak(VoxType vox, HouseClass * house, COORDINATE coord)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = house != 0;
	Record.Speak_LastCoord = (unsigned)coord;
}
void Speak(VoxType vox, HouseClass * house)
{
	Record.Speak_Calls++;
	Record.Speak_LastVox = (int)vox;
	Record.Speak_LastHouseNonNull = house != 0;
	Record.Speak_LastCoord = 0;
}
TARGET As_Target(CELL cell)
{
	Record.AsTargetCell_Calls++;
	Record.AsTargetCell_Last = (int)cell;
	return Build_Target(KIND_CELL, cell);
}
TARGET As_Target(COORDINATE coord)
{
	Record.AsTargetCoord_Calls++;
	Record.AsTargetCoord_Last = (unsigned)coord;
	return Build_Target(KIND_CELL, Coord_Cell(coord));
}
TechnoClass * As_Techno(TARGET target)
{
	Record.AsTechno_Calls++;
	Record.AsTechno_Last = (int)target;
	return 0;
}
CELL As_Cell(TARGET target)
{
	Record.AsCell_Calls++;
	Record.AsCell_Last = (int)target;
	return 0;
}
COORDINATE As_Coord(TARGET target)
{
	Record.AsCoord_Calls++;
	Record.AsCoord_Last = (int)target;
	return 0;
}
void FootClass::Code_Pointers(void) {}
void FootClass::Decode_Pointers(void) {}
// --- TechnoClass base recorder defs (RA TECHNO.H decls, de-virtualised) ---
bool TechnoClass::Is_Allowed_To_Retaliate(TechnoClass const * source) const { return (bool)0; }
int TechnoClass::What_Weapon_Should_I_Use(TARGET target) const { return (int)0; }
ActionType TechnoClass::What_Action(CELL cell) const { return (ActionType)0; }
ActionType TechnoClass::What_Action(ObjectClass const * target) const { return (ActionType)0; }
HousesType TechnoClass::Owner(void) const { return (HousesType)0; }
bool TechnoClass::Can_Player_Fire(void) const { return (bool)0; }
bool TechnoClass::Can_Player_Move(void) const { return (bool)0; }
bool TechnoClass::Is_Weapon_Equipped(void) const { return (bool)0; }
int TechnoClass::Refund_Amount(void) const { return (int)0; }
int TechnoClass::Risk(void) const { return (int)0; }
int TechnoClass::Threat_Range(int control) const { return (int)0; }
void TechnoClass::Player_Assign_Mission(MissionType order, TARGET target, TARGET destination)  {}
bool TechnoClass::Target_Something_Nearby(ThreatType threat)  { return (bool)0; }
void TechnoClass::Stun(void)  {}
bool TechnoClass::In_Range(COORDINATE coord, int which) const { return (bool)0; }
bool TechnoClass::In_Range(TARGET target, int which, bool reciprocal_check) const { return (bool)0; }
bool TechnoClass::In_Range(ObjectClass const * target, int which, bool reciprocal_check) const { return (bool)0; }
TARGET TechnoClass::Greatest_Threat(ThreatType threat) const { return (TARGET)0; }
void TechnoClass::Assign_Target(TARGET target)  {}
void TechnoClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom)  {}
bool TechnoClass::Restore_Mission(void)  { return (bool)0; }
int TechnoClass::Weapon_Range(int which) const { return (int)0; }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)  { return (ResultType)0; }
void TechnoClass::AI(void)  {}
bool TechnoClass::Revealed(HouseClass * house)  { return (bool)0; }
RadioMessageType TechnoClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)  { return (RadioMessageType)0; }
void TechnoClass::Debug_Dump(MonoClass *mono) const {}
bool TechnoClass::Mark(MarkType mark)  { return (bool)0; }
void TechnoClass::Do_Shimmer(void)  {}
void TechnoClass::Per_Cell_Process(PCPType why)  {}
void TechnoClass::Enter_Idle_Mode(bool initial)  {}
bool TechnoClass::Unlimbo(COORDINATE , DirType facing)  { return (bool)0; }
void TechnoClass::Detach(TARGET target, bool all)  {}
PathType * FootClass::Find_Path(CELL cell, FacingType * path, int maxdepth, MoveType moveflag) { (void)cell; (void)path; (void)maxdepth; (void)moveflag; return 0; }

void Sound_Effect(int voc, int volume, int balance) { (void)voc; (void)volume; (void)balance; }
void TeamClass::Scan_Limit(void) {}
bool HouseClass::Flag_Attach(CELL cell, bool set_home) { (void)cell; (void)set_home; return(false); }
bool HouseClass::Flag_Attach(UnitClass * object, bool set_home) { (void)object; (void)set_home; return(false); }
void CellClass::Shimmer(void) {}
void CellClass::Incoming(COORDINATE threat, bool forced, bool nokidding) { (void)threat; (void)forced; (void)nokidding; }
ObjectClass * CellClass::Cell_Object(int x, int y) const { (void)x; (void)y; return 0; }
int FootClass::Optimize_Moves(PathType * path, MoveType threshhold) { (void)path; (void)threshhold; return(0); }
bool TechnoClass::Is_In_Same_Zone(CELL cell) const { (void)cell; return(false); }
extern "C" void CNC_Drive_Set_Scenario(unsigned value) { Scenario = value; }
extern "C" unsigned CNC_Drive_Get_Scenario(void) { return(Scenario); }
GroundType const Ground[LAND_COUNT] = {};
unsigned Scenario = 0;

// --- FootClass inherited recorder defs ---
RadioMessageType FootClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)  { return (RadioMessageType)0; }
bool FootClass::Can_Demolish(void) const { return (bool)0; }
COORDINATE FootClass::Sort_Y(void) const { return (COORDINATE)0; }
COORDINATE FootClass::Likely_Coord(void) const { return (COORDINATE)0; }
void FootClass::Assign_Destination(TARGET target) { NavCom = target; }
bool FootClass::Unlimbo(COORDINATE , DirType dir)  { return (bool)0; }
void FootClass::Active_Click_With(ActionType action, ObjectClass * object)  {}
void FootClass::Active_Click_With(ActionType action, CELL cell)  {}
void FootClass::Stun(void)  {}
ResultType FootClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)  { return (ResultType)0; }
void FootClass::Death_Announcement(TechnoClass const * source) const {}
void FootClass::AI(void)  {}
void FootClass::Sell_Back(int control)  {}
int FootClass::Offload_Tiberium_Bail(void)  { return (int)0; }
TARGET FootClass::Greatest_Threat(ThreatType method) const { return (TARGET)0; }
void FootClass::Detach(TARGET target, bool all)  {}
void FootClass::Detach_All(bool all)  {}
int FootClass::Mission_Retreat(void)  { return (int)0; }
int FootClass::Mission_Enter(void)  { return (int)0; }
int FootClass::Mission_Move(void)  { return (int)0; }
int FootClass::Mission_Capture(void)  { return (int)0; }
int FootClass::Mission_Attack(void)  { return (int)0; }
int FootClass::Mission_Guard(void)  { return (int)0; }
int FootClass::Mission_Hunt(void)  { return (int)0; }
int FootClass::Mission_Guard_Area(void)  { return (int)0; }
void FootClass::Debug_Dump(MonoClass *mono) const {}
void FootClass::Per_Cell_Process(PCPType why)  {}
void FootClass::Approach_Target(void)  {}
void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { MissionClass::Override_Mission(mission, tarcom, navcom); }
bool FootClass::Restore_Mission(void)  { return (bool)0; }
FootClass::FootClass(RTTIType rtti, int id, HousesType house) :
	TechnoClass(rtti, id, house),
	IsScanLimited(false), IsInitiated(false), IsNewNavCom(false),
	IsPlanningToLook(false), IsDeploying(false), IsFiring(false),
	IsRotating(false), IsDriving(false), IsUnloading(false),
	IsFormationMove(false), IsNavQueueLoop(false), IsScattering(false),
	IsMovingOntoBridge(false), Speed(0), SpeedBias(1),
	XFormOffset(0x80000000), YFormOffset(0x80000000),
	NavCom(TARGET_NONE), SuspendedNavCom(TARGET_NONE), Team(0),
	Group(255), Member(0), PathThreshhold(MOVE_CLOAK), PathDelay(0),
	TryTryAgain(PATH_RETRY), BaseAttackTimer(0),
	FormationSpeed(SPEED_FOOT), FormationMaxSpeed(MPH_IMMOBILE),
	HeadToCoord(0)
{
	IsSecondShot = false;
	Path[0] = FACING_NONE;
	for (int index = 0; index < 10; index++) NavQueue[index] = TARGET_NONE;
}
extern "C" void CNC_Drive_Set_GameActive(int) {}
void TechnoClass::Kill_Cargo(TechnoClass * source) { (void)source; }
void TechnoClass::Look(bool incremental) { (void)incremental; }
