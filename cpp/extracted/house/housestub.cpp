#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The recorder definitions and global state for `house.cpp` -- the Tiberian
// Dawn copy. This translation unit is the harness's second TU and is not
// translated; the Rust side carries the same recorders in `lib.rs`.
#include "housestub.h"
#include "house.h"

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

TFixedIHeapClass<HouseTypeClass> HouseTypes;
TFixedIHeapClass<TriggerTypeClass> TriggerTypes;
BuildingTypeClass BuildingTypes[STRUCT_COUNT];
UnitTypeClass UnitTypes[UNIT_COUNT];
InfantryTypeClass InfantryTypes[INFANTRY_COUNT];
AircraftTypeClass AircraftTypes[AIRCRAFT_COUNT];
DynamicVectorClass<TeamTypeClass *> TeamTypes;
OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

SuperClass::SuperClass(int recharge, bool powered, VoxType charging, VoxType ready, VoxType impatient, VoxType suspend)
	: IsPowered(powered ? 1 : 0), IsPresent(0), IsOneTime(0), IsReady(0), IsSuspended(0), OldStage(0), SuspendTime(0),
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

HousesType TechnoClass::Owner(void) const { return(House ? (HousesType)(*House) : HOUSE_NONE); }
BuildingClass * TechnoClass::As_Building(void) const { return((BuildingClass *)this); }
UnitClass * TechnoClass::As_Unit(void) const { return((UnitClass *)this); }
bool TechnoClass::Is_Weapon_Equipped(void) const { return(false); }
int TechnoClass::Cost_Of(void) const { return(0); }
void TechnoClass::Take_Damage(int damage, int distance, WarheadType warhead, TechnoClass * source, bool force) { (void)damage; (void)distance; (void)warhead; (void)source; (void)force; }

void FootClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }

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

void UnitTrackerClass::Increment_Unit_Total(int id) { (void)id; }
void UnitTrackerClass::Increment_Captured_Unit_Total(int id) { (void)id; }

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

void Speak(VoxType vox) { (void)vox; }
void Sound_Effect(int sound) { (void)sound; }
void Validate_Error(char const * name) { (void)name; }
int IRandom(int min, int max) { (void)min; (void)max; return(0); }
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

TechnoClass * TechnoClass::Who_Can_Build_Me(bool must_have_frame, bool must_have_power) { (void)must_have_frame; (void)must_have_power; return(0); }
int TechnoClass::Transmit_Message(RadioMessageType message, TechnoClass * source) { (void)message; (void)source; return(0); }
void TechnoClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }
bool TechnoClass::Exit_Object(TechnoClass * techno) { (void)techno; return(false); }
short const * TechnoClass::Occupy_List(bool standing) const { (void)standing; return(0); }

int TechnoClass::Anti_Air(void) const { return(0); }
int TechnoClass::Anti_Armor(void) const { return(0); }
int TechnoClass::Anti_Infantry(void) const { return(0); }

bool BuildingClass::Sell_Back(int flag) { (void)flag; return(false); }
int BuildingClass::Anti_Air(void) const { return(0); }
int BuildingClass::Anti_Armor(void) const { return(0); }
int BuildingClass::Anti_Infantry(void) const { return(0); }
void BuildingClass::Mark(MarkType mark) { (void)mark; }
int BuildingClass::Value(void) const { return(0); }
bool BuildingClass::Commence(void) { return(false); }
int BuildingClass::Health_Ratio(void) const { return(0); }
bool BuildingClass::Passes_Proximity_Check(CELL cell) { (void)cell; return(false); }
void BuildingClass::Update_Specials(void) {}
void BuildingClass::Update_Buildables(void) {}

void UnitClass::Mark(MarkType mark) { (void)mark; }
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

bool TechnoTypeClass::Legal_Placement(CELL cell) const { (void)cell; return(false); }

TeamTypeClass const * TeamTypeClass::Suggested_New_Team(HouseClass * house, cnc_ulong ascan, cnc_ulong uscan, cnc_ulong iscan, cnc_ulong vscan, bool alertcheck) { (void)house; (void)ascan; (void)uscan; (void)iscan; (void)vscan; (void)alertcheck; return(0); }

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

UnitClass::UnitClass(UnitType type, HousesType house) : Flagged(house), TiberiumUnloadRefinery(0) { (void)type; RTTI = RTTI_UNIT; }
AnimClass::AnimClass(AnimType type, COORDINATE coord) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { (void)type; Coord = coord; RTTI = RTTI_ANIM; }
BulletClass::BulletClass(BulletType type) : Class(0), Payback(0), Altitude(0), Riser(0), TarCom(0) { (void)type; RTTI = RTTI_BULLET; }

void Speak(VoxType vox, HouseClass * house) { (void)vox; (void)house; }
void Sound_Effect(int sound, COORDINATE coord) { (void)sound; (void)coord; }
int TechnoClass::Transmit_Message(RadioMessageType message) { (void)message; return(0); }
void MapClass::Set_Cursor_Shape(short const * list) { (void)list; }
void TeamClass::Remove(AircraftClass * aircraft) { (void)aircraft; }
void RegionClass::Adjust_Threat(int threat, bool negative) { Threat += negative ? -threat : threat; }
bool FactoryClass::Set(int const & type, HouseClass & house) { (void)type; (void)&house; return(false); }

/* Red Alert house-unit recorder definitions (wave 2). */
const fixed fixed::_1_2 = fixed(1, 2);
const fixed fixed::_1_3 = fixed(1, 3);
const fixed fixed::_1_4 = fixed(1, 4);
const fixed fixed::_3_4 = fixed(3, 4);
const fixed fixed::_2_3 = fixed(2, 3);

ChronalVortexClass ChronalVortex;
DynamicVectorClass<VesselClass *> Vessels;
VesselTypeClass VesselTypes[VESSEL_COUNT];
KeyboardClass * Keyboard = 0;
bool TimeQuake = false;
bool RunningAsDLL = false;
GraphicBufferClass HidPage;
DynamicVectorClass<ObjectClass *> CurrentObject;
ColorRemapStub ColorRemaps[PCOLOR_COUNT];
char const * const QuarryName[QUARRY_COUNT] = {"", "", "", "", "", "", "", "", "", "", "", ""};

void MonoClass::Fill_Attrib(int x, int y, int width, int height, int attrib) { (void)x; (void)y; (void)width; (void)height; (void)attrib; }
void MonoClass::Printf(char const * fmt, ...) { (void)fmt; }
void MonoClass::Set_Cursor(int x, int y) { (void)x; (void)y; }

void TechnoClass::Mark(MarkType mark) { (void)mark; }
void TechnoClass::Assign_Target(TARGET target) { TarCom = target; }
bool DriveClass::Teleport_To(CELL cell) { (void)cell; return(false); }
bool UnitClass::Is_Recruitable(HouseClass const * house) const { (void)house; return(false); }
bool InfantryClass::Is_Recruitable(HouseClass const * house) const { (void)house; return(false); }
void InfantryClass::Mark(MarkType mark) { (void)mark; }
bool VesselClass::Is_Recruitable(HouseClass const * house) const { (void)house; return(false); }
void VesselClass::Mark(MarkType mark) { (void)mark; }
void VesselClass::Do_Uncloak(void) {}
bool VesselClass::operator==(VesselType type) const { return(Class && Class->Type == type); }
bool VesselClass::operator!=(VesselType type) const { return(!(*this == type)); }
bool BuildingClass::operator!=(StructType type) const { return(!(*this == type)); }
void BuildingClass::Begin_Mode(BStateType bstate) { (void)bstate; }
int BuildingTypeClass::Raw_Cost(void) const { return(Cost); }
void TeamClass::Remove(VesselClass * vessel) { (void)vessel; }
TechnoClass * CellClass::Cell_Techno(int x, int y) const { (void)x; (void)y; return(Cell_Techno()); }
void MapClass::Zone_Reset(int flags) { (void)flags; }
void MapClass::Sight_From(CELL cell, int range, HouseClass * house, bool safemargin) { (void)cell; (void)range; (void)house; (void)safemargin; }
void MapClass::Set_Jammed(HouseClass * house, bool jammed) { (void)house; (void)jammed; }
void MapClass::Radar_Pixel(CELL cell) { (void)cell; }
void MapClass::Flash_Power(void) {}
void MapClass::Flash_Money(void) {}
void MapClass::All_To_Look(HouseClass * house) { (void)house; }
void MapClass::Activate_Pulse(void) {}
void MapClass::Shroud_The_Map(HouseClass * house) { (void)house; }
COORDINATE MapClass::Nearby_Location(CELL cell, SpeedType speed, MoveType zones, MZoneType mzone) { (void)speed; (void)zones; (void)mzone; return(Cell_Coord(cell)); }
void ScenarioClass::Do_BW_Fade(void) {}
void CCINIClass::Clear(void) {}
int CCINIClass::Get_Owners(char const * section, char const * key, int def) { (void)section; (void)key; return(def); }
void CCINIClass::Put_Owners(char const * section, char const * key, int value) { (void)section; (void)key; (void)value; }
SourceType CCINIClass::Get_SourceType(char const * section, char const * key, SourceType def) { (void)section; (void)key; return(def); }
void CCINIClass::Put_SourceType(char const * section, char const * key, SourceType value) { (void)section; (void)key; (void)value; }
void MessagesClass::Add_Message(char const * player, int id, char const * text, int color, int flags, int duration) { (void)player; (void)id; (void)text; (void)color; (void)flags; (void)duration; }
void Detach_This_From_All(TARGET target, bool all) { ObjectClass::Detach_This_From_All(target, all); }
TriggerClass * As_Trigger(TARGET target) { (void)target; return(0); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }
bool Is_Target_Trigger(TARGET target) { (void)target; return(false); }
void Do_Reinforcements(TeamTypeClass const * teamtype) { (void)teamtype; }

bool TriggerClass::Spring(TEventType event, ObjectClass * object, CELL cell, bool forced) { (void)event; (void)object; (void)cell; (void)forced; return(false); }
BulletClass::BulletClass(BulletType id, TARGET target, TechnoClass * payback, int strength, WarheadType warhead, int speed) : Class(0), Payback(payback), Altitude(0), Riser(0), TarCom(target) { (void)id; (void)strength; (void)warhead; (void)speed; RTTI = RTTI_BULLET; }
void CCINIClass::Clear(char const * section) { (void)section; }
COORDINATE MapClass::Nearby_Location(CELL cell, SpeedType speed, int zones, MZoneType mzone, bool force) { (void)speed; (void)zones; (void)mzone; (void)force; return(Cell_Coord(cell)); }

bool NewUnitsEnabled = false;
bool OverrideNewUnitsEnabled = false;
fixed ChronoTankDuration;
bool UnitClass::operator!=(UnitType type) const { return(!(*this == type)); }
bool MPSuperWeaponDisable = false;
bool RedrawOptionsMenu = false;
bool NowSavingGame = false;
void On_Special_Weapon_Targetting(HouseClass const * player_ptr, SpecialWeaponType weapon_type) { (void)player_ptr; (void)weapon_type; }
