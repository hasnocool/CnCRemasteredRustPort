#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The recorder definitions and global state for `house.cpp` -- the Tiberian
// Dawn copy. This translation unit is the harness's second TU and is not
// translated; the Rust side carries the same recorders in `lib.rs`.
#include "buildingstub.h"
#include "building.h"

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
RadioMessageType RadioClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param) { (void)from; (void)param; return(message); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, cnc_long & param, RadioClass * to) { (void)param; (void)to; return((RadioMessageType)0); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, RadioClass * to) { (void)to; return((RadioMessageType)0); }
COORDINATE Adjacent_Cell(COORDINATE coord, DirType dir) { (void)dir; return(coord); }

HousesType TechnoClass::Owner(void) const { return(House && (HouseTypeClass const *)House->Class ? ((HouseTypeClass const *)House->Class)->House : HOUSE_NONE); }
BuildingClass * TechnoClass::As_Building(void) const { return((BuildingClass *)this); }
UnitClass * TechnoClass::As_Unit(void) const { return((UnitClass *)this); }
bool TechnoClass::Is_Weapon_Equipped(void) const { return(false); }
int TechnoClass::Cost_Of(void) const { return(0); }

void FootClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }

bool UnitClass::Enter_Idle_Mode(void) { return(false); }
bool UnitClass::Exit_Object(void) { return(false); }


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
void TechnoClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }
bool TechnoClass::Exit_Object(TechnoClass * techno) { (void)techno; return(false); }
short const * TechnoClass::Occupy_List(bool standing) const { (void)standing; return(0); }

int TechnoClass::Anti_Air(void) const { return(0); }
int TechnoClass::Anti_Armor(void) const { return(0); }
int TechnoClass::Anti_Infantry(void) const { return(0); }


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

UnitClass::UnitClass(UnitType type, HousesType house) : Flagged(house), TiberiumUnloadRefinery(0) { (void)type; RTTI = RTTI_UNIT; }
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

HouseClass::HouseClass(void)
	: RTTI(RTTI_HOUSE), ID(0), Difficulty(DIFF_NORMAL), ActLike(HOUSE_NONE),
	  IsActive(0), IsHuman(0), WasHuman(0), IsPlayerControl(0), IsStarted(0),
	  IsAlerted(0), IsBaseBuilding(0), IsDiscovered(0), IsMaxedOut(0), IsDefeated(0),
	  IsToDie(0), IsToWin(0), IsToLose(0), IsCivEvacuated(0), IsRecalcNeeded(0),
	  IsVisionary(0), IsTiberiumShort(0), IsSpied(0), IsThieved(0), DidRepair(0),
	  IsGPSActive(0), IsBuiltSomething(0), IsResigner(0), IsGiverUpper(0),
	  IsParanoid(0), IsToLook(0), IsQueuedMovementToggle(0), IQ(0),
	  State((StateType)0), JustBuiltStructure(STRUCT_NONE),
	  JustBuiltInfantry((InfantryType)-1), JustBuiltUnit((UnitType)-1),
	  JustBuiltAircraft((AircraftType)-1), JustBuiltVessel((VesselType)-1),
	  Blockage(0), BScan(0), ActiveBScan(0), OldBScan(0), UScan(0), ActiveUScan(0),
	  OldUScan(0), IScan(0), ActiveIScan(0), OldIScan(0), AScan(0), ActiveAScan(0),
	  OldAScan(0), VScan(0), ActiveVScan(0), OldVScan(0), CreditsSpent(0),
	  HarvestedCredits(0), StolenBuildingsCredits(0), CurUnits(0), CurBuildings(0),
	  CurInfantry(0), CurVessels(0), CurAircraft(0), Tiberium(0), Credits(0), Capacity(0),
	  AircraftTotals(0), InfantryTotals(0), UnitTotals(0), BuildingTotals(0), VesselTotals(0),
	  AircraftFactories(0), InfantryFactories(0), UnitFactories(0), VesselFactories(0),
	  BuildingFactories(0), Power(0), Drain(0), AircraftFactory(-1), InfantryFactory(-1),
	  UnitFactory(-1), VesselFactory(-1), BuildingFactory(-1), Radar((RadarEnum)0),
	  FlagLocation(0), FlagHome(0), UnitsLost(0), BuildingsLost(0), WhoLastHurtMe(HOUSE_NONE),
	  StartLocationOverride(0), Center(0), Radius(0), LATime(0), LAType(RTTI_NONE),
	  LAZone(ZONE_NONE), LAEnemy(HOUSE_NONE), ToCapture(0), RadarSpied(0), PointTotal(0),
	  Enemy(HOUSE_NONE), NukeDest(0)
{
	for (int i = 0; i < HOUSE_COUNT; i++) { UnitsKilled[i] = 0; BuildingsKilled[i] = 0; }
	for (int i = 0; i < ZONE_COUNT; i++) { ZoneInfo[i].AirDefense = 0; ZoneInfo[i].ArmorDefense = 0; ZoneInfo[i].InfantryDefense = 0; }
}
cnc_long HouseClass::Available_Money(void) const { return(Tiberium + Credits); }
void HouseClass::Spend_Money(unsigned money)
{
	unsigned paid = money;
	if ((cnc_long)paid > Tiberium) { paid = (unsigned)Tiberium; }
	Tiberium -= paid;
	Credits -= (cnc_long)(money - paid);
	CreditsSpent += money;
}
void HouseClass::Refund_Money(unsigned money) { Credits += (cnc_long)money; }
void HouseClass::Harvested(unsigned tiberium)
{
	HarvestedCredits += tiberium;
	Tiberium += (cnc_long)tiberium;
	if (Tiberium > Capacity) { Tiberium = Capacity; IsMaxedOut = 1; }
}
int HouseClass::Adjust_Capacity(int adjust, bool inanger)
{
	Capacity += adjust;
	if (Capacity < 0) Capacity = 0;
	(void)inanger;
	return(0);
}
void HouseClass::Adjust_Power(int adjust) { Power += adjust; }
void HouseClass::Adjust_Drain(int adjust) { Drain += adjust; }
int HouseClass::Power_Fraction(void) const
{
	if (Drain == 0) return(0x0100);
	return((int)Cardinal_To_Fixed((unsigned)Drain, (unsigned)Power));
}
int HouseClass::Tiberium_Fraction(void) const
{
	if (Capacity == 0) return(0);
	return((int)Cardinal_To_Fixed((unsigned)Capacity, (unsigned)Tiberium));
}
bool HouseClass::Is_Ally(HousesType house) const { return(house == ID); }
bool HouseClass::Is_Ally(HouseClass const * house) const { return(house && house->ID == ID); }
bool HouseClass::Is_Ally(TechnoClass const * techno) const { return(techno && techno->Owner() == ID); }
bool HouseClass::Is_Ally(ObjectClass const * object) const { (void)object; return(false); }
FactoryClass * HouseClass::Fetch_Factory(RTTIType type) { (void)type; return(0); }
int * HouseClass::Factory_Counter(RTTIType type)
{
	switch (type) {
		case RTTI_BUILDING: return(&BuildingFactories);
		case RTTI_UNIT: return(&UnitFactories);
		case RTTI_INFANTRY: return(&InfantryFactories);
		case RTTI_AIRCRAFT: return(&AircraftFactories);
		case RTTI_VESSEL: return(&VesselFactories);
		default: return(&BuildingFactories);
	}
}
void HouseClass::Abandon_Production(RTTIType type) { (void)type; }
bool HouseClass::Can_Build(TechnoTypeClass const * type, HousesType house) const { (void)type; (void)house; return(false); }
void HouseClass::Check_Pertinent_Structures(void) {}
void HouseClass::Recalc_Center(void) {}
void HouseClass::Active_Add(TechnoClass * techno) { (void)techno; }
void HouseClass::Active_Remove(TechnoClass * techno) { (void)techno; }
void HouseClass::Tracking_Add(TechnoClass * techno) { (void)techno; }
void HouseClass::Tracking_Remove(TechnoClass * techno) { (void)techno; }
COORDINATE HouseClass::Where_To_Go(FootClass * foot) { (void)foot; return(Center); }
COORDINATE HouseClass::Find_Build_Location(BuildingClass * building) { (void)building; return(Center); }
ZoneType HouseClass::Which_Zone(TechnoClass * techno) { (void)techno; return(ZONE_NONE); }
void HouseClass::Attacked(TechnoClass * techno) { (void)techno; }
void HouseClass::Stole(int amount) { Credits += amount; }
void HouseClass::Production_Begun(TechnoClass * techno) { (void)techno; }
TechnoTypeClass const * HouseClass::Suggest_New_Object(RTTIType type, bool kennel) const { (void)type; (void)kennel; return(0); }
void const * HouseClass::Remap_Table(bool blush, RemapType remap) const { (void)blush; (void)remap; return(0); }
fixed ObjectClass::Health_Ratio(void) const { return(fixed(1)); }
fixed TechnoClass::Health_Ratio(void) const
{
	if (ClassOf && ClassOf->MaxStrength > 0) return(fixed(Strength, ClassOf->MaxStrength));
	return(fixed(1));
}
bool MissionClass::Commence(void) { return(false); }
void MonoClass::Printf(char const * fmt, ...) { (void)fmt; }
void MonoClass::Set_Cursor(int x, int y) { (void)x; (void)y; }
void MonoClass::Fill_Attrib(int x, int y, int width, int height, int attrib) { (void)x; (void)y; (void)width; (void)height; (void)attrib; }

bool GameActive = true;
bool Debug_Map = false;
int IsTheaterShape = 0;
DynamicVectorClass<VesselClass *> Vessels;
DynamicVectorClass<EventClass> OutList;
MissionControlClass MissionControl[MISSION_COUNT];
void * shapefile = 0;
int const UnitClass::BodyShape[32] = {0};
TechnoClass::TechnoClass(RTTIType rtti, int id, HousesType house) : RadioClass(), ArchiveTarget(0), House(0), Cloak((CloakType)0), TarCom(0), SuspendedTarCom(0), Arm(0), Ammo(0), LineCount(0), LineFrame(0), LineMaxFrames(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0), ClassOf(0)
{
	RTTI = rtti; ID = id;
	static HouseClass stub_houses[HOUSE_COUNT];
	if (house >= 0 && HOUSE_COUNT > house) { House = &stub_houses[(int)house]; House->ActLike = house; }
	IsActive = 1; IsInLimbo = 0;
	for (int i = 0; i < HOUSE_COUNT; i++) FlashCountPerPlayer[i] = 0;
}
TechnoClass::TechnoClass(NoInitClass const & x) : RadioClass(x), ArchiveTarget(0), House(0), Cloak((CloakType)0), TarCom(0), SuspendedTarCom(0), Arm(0), Ammo(0), LineCount(0), LineFrame(0), LineMaxFrames(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0), ClassOf(0) { (void)x; }
const fixed fixed::_1_2(1, 2);
void TechnoClass::AI(void) {}
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)
{
	(void)damage; (void)distance; (void)warhead; (void)source; (void)forced;
	return(RESULT_NONE);
}
AnimClass::AnimClass(AnimType type, COORDINATE coord, unsigned char timedelay, char loop) : ObjectClass(), Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0)
{
	RTTI = RTTI_ANIM; Coord = coord; (void)type; (void)timedelay; (void)loop;
}
VesselType VesselTypeClass::From_Name(char const * name) { (void)name; return((VesselType)-1); }
VesselTypeClass const & VesselTypeClass::As_Reference(VesselType type) { static VesselTypeClass ref; ref.Type = type; return(ref); }
ObjectClass * VesselTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
COORDINATE Coord_Add(COORDINATE a, COORDINATE b) { return(XY_Coord(Coord_X(a) + Coord_X(b), Coord_Y(a) + Coord_Y(b))); }
COORDINATE Coord_Snap(COORDINATE coord) { return(coord); }
COORDINATE Coord_Scatter(COORDINATE coord, unsigned distance, bool lock) { (void)distance; (void)lock; return(coord); }
COORDINATE As_Coord(TARGET target) { (void)target; return(0); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }
AircraftClass * As_Aircraft(TARGET target) { (void)target; return(0); }
DirType Direction(CELL cell1, CELL cell2) { (void)cell1; (void)cell2; return(DIR_N); }
int Distance(TARGET target1, TARGET target2) { (void)target1; (void)target2; return(0); }
int Lepton_To_Pixel(int lepton) { return(lepton >> 8); }
bool Percent_Chance(int percent) { (void)percent; return(false); }
bool Is_MCV_Deploy(void) { return(false); }
bool Is_Target_Aircraft(TARGET target) { (void)target; return(false); }
bool Is_Owned_By_Player(TechnoClass * techno) { return(techno && techno->Is_Owned_By_Player()); }
bool Is_Selected_By_Player(TechnoClass * techno) { return(techno && techno->Is_Selected_By_Player()); }
bool Is_Discovered_By_Player(TechnoClass * techno) { return(techno && techno->Is_Discovered_By_Player()); }
int Dir_To_32(DirType dir) { return((int)dir & 31); }
int Get_Mouse_X(void) { return(0); }
int Get_Mouse_Y(void) { return(0); }
void Shake_The_Screen(int shakes, HousesType house) { (void)shakes; (void)house; }
void Base_Is_Attacked(TechnoClass * source) { (void)source; }
void Techno_Draw_Object(void const * sf, int shapenum, int x, int y, WindowNumberType window) { (void)sf; (void)shapenum; (void)x; (void)y; (void)window; }
void Record_The_Kill(TechnoClass * techno) { (void)techno; }
void Player_Assign_Mission(MissionType mission, TARGET target) { (void)mission; (void)target; }
COORDINATE Nearby_Location(TechnoClass * techno) { return(techno ? techno->Coord : 0); }

void const * ObjectTypeClass::SelectShapes = 0;
DynamicVectorClass<BuildingTypeClass *> BuildingTypes;
bool VesselClass::operator==(VesselType type) const { return(Class && Class->Type == type); }
DirType TechnoClass::Direction(COORDINATE coord) const { return(::Direction(Center_Coord(), coord)); }
DirType TechnoClass::Direction(TARGET target) const { return(::Direction(Center_Coord(), As_Coord(target))); }
DirType TechnoClass::Direction(CELL cell) const { return(::Direction(Coord_Cell(Center_Coord()), cell)); }
int TechnoClass::Distance(TARGET target) const { (void)target; return(0); }
int TechnoClass::Distance(COORDINATE coord) const { return(::Distance(Center_Coord(), coord)); }
int TechnoClass::Distance(AbstractClass const * object) const { (void)object; return(0); }
BulletClass::BulletClass(BulletType id, TARGET target, TechnoClass * payback, int strength, WarheadType warhead, int speed) : ObjectClass(), Class(0), Payback(payback), Altitude(0), Riser(0), TarCom(target)
{
	RTTI = RTTI_BULLET; (void)id; (void)strength; (void)warhead; (void)speed;
}
AnimClass::AnimClass(AnimType type, COORDINATE coord, unsigned char timedelay) : ObjectClass(), Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0)
{
	RTTI = RTTI_ANIM; Coord = coord; (void)type; (void)timedelay;
}
InfantryClass::InfantryClass(InfantryType type, HousesType house) : FootClass(), Class(0), Doing((DoType)0), StopDriverFrame(0), Fear(0)
{
	RTTI = RTTI_INFANTRY; (void)type; (void)house;
}
AircraftClass::AircraftClass(AircraftType type, HousesType house) : FootClass(), Class(0), Jitter(0), Altitude(0), AttacksRemaining(0), ReinforcementStart(0), SpeedAccum(0), SpeedAdd((MPHType)0)
{
	RTTI = RTTI_AIRCRAFT; (void)type; (void)house;
}
void Sidebar_Glyphx_Add(RTTIType type, int id, HouseClass * house, bool buildable) { (void)type; (void)id; (void)house; (void)buildable; }
CELL Adjacent_Cell(CELL cell, FacingType facing) { (void)facing; return(cell); }
void Techno_Draw_Object_Virtual(void const * sf, int shapenum, int x, int y, WindowNumberType window, DirType dir, int scale, char const * name) { (void)sf; (void)shapenum; (void)x; (void)y; (void)window; (void)dir; (void)scale; (void)name; }
void CC_Draw_Shape(void const * sf, int shapenum, int x, int y, WindowNumberType window, int flags) { (void)sf; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; }
void CC_Draw_Shape(void const * sf, int shapenum, int x, int y, WindowNumberType window, int flags, void const * remapper) { (void)sf; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)remapper; }
bool Can_Repair(TechnoClass * techno) { (void)techno; return(false); }
AnimClass * As_Animation(TARGET target) { (void)target; return(0); }
TriggerTypeClass * TriggerTypeClass::From_Name(char const * name) { (void)name; return(0); }
TriggerClass * Find_Or_Make(TriggerTypeClass * trigtype) { (void)trigtype; return(0); }
HouseClass * HouseClass::As_Pointer(HousesType house) { (void)house; return(0); }

TechnoClass * As_Techno(TARGET target, bool check_active) { (void)check_active; return(As_Techno(target)); }
FireErrorType TechnoClass::Can_Fire(TARGET target, int which) const { (void)target; (void)which; return(FIRE_OK); }
bool TechnoClass::Revealed(HouseClass * house) { (void)house; return(false); }
void TechnoClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
void TechnoClass::Detach_All(bool all) { (void)all; }
InfantryType TechnoClass::Crew_Type(void) const { return((InfantryType)-1); }
void const * TechnoClass::Get_Image_Data(void) const { return(0); }
int TechnoClass::Value(void) const { return(0); }
short const * TechnoClass::Overlap_List(bool redraw) const { (void)redraw; return(0); }
void Speak(int vox) { (void)vox; }
int CCINIClass::Entry_Count(char const * section) { (void)section; return(0); }
char const * CCINIClass::Get_Entry(char const * section, int index) { (void)section; (void)index; return(""); }
void CCINIClass::Clear(char const * section) { (void)section; }
char const * CCINIClass::Get_String(char const * section, char const * key, char const * def, char * buffer, int len) { (void)section; (void)key; (void)len; if (buffer) buffer[0] = 0; return(def ? def : ""); }

TechnoClass * TechnoClass::As_Techno(TARGET target) { return(::As_Techno(target)); }
