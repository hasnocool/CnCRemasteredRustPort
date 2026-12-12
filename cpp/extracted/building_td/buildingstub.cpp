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

HousesType TechnoClass::Owner(void) const { return(House ? (HousesType)(*House) : HOUSE_NONE); }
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
int TechnoClass::Transmit_Message(RadioMessageType message, TechnoClass * source) { (void)message; (void)source; return(0); }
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
BulletClass::BulletClass(BulletType type) : Class(0), Payback(0), Altitude(0), Riser(0), TarCom(0) { (void)type; RTTI = RTTI_BULLET; }

bool TriggerClass::Spring(EventType event, HousesType house) { (void)event; (void)house; return(false); }
bool TriggerClass::Spring(EventType event, HousesType house, int value) { (void)event; (void)house; (void)value; return(false); }
void Speak(VoxType vox, HouseClass * house) { (void)vox; (void)house; }
void Sound_Effect(int sound, COORDINATE coord) { (void)sound; (void)coord; }
int TechnoClass::Transmit_Message(RadioMessageType message) { (void)message; return(0); }
void MapClass::Set_Cursor_Shape(short const * list) { (void)list; }
void TeamClass::Remove(AircraftClass * aircraft) { (void)aircraft; }
void RegionClass::Adjust_Threat(int threat, bool negative) { Threat += negative ? -threat : threat; }
bool FactoryClass::Set(int const & type, HouseClass & house) { (void)type; (void)&house; return(false); }

RadioMessageType RadioClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param) { (void)from; (void)message; (void)param; return((RadioMessageType)0); }
bool RadioClass::In_Radio_Contact(void) const { return(false); }
bool RadioClass::Is_Something_Attached(void) const { return(false); }
int RadioClass::Transmit_Message(RadioMessageType message, RadioClass * source) { (void)message; (void)source; return(0); }
int TechnoClass::Transmit_Message(RadioMessageType message, RadioClass * source) { (void)message; (void)source; return(0); }

void MonoClass::Printf(char const * fmt, ...) { (void)fmt; }
void MonoClass::Set_Cursor(int x, int y) { (void)x; (void)y; }
void MonoClass::Text_Print(char const * text, int x, int y) { (void)text; (void)x; (void)y; }
unsigned TechnoClass::Health_Ratio(void) const { return(0x0100); }
void TechnoClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
int TechnoClass::Fetch_Stage(void) const { return(0); }
void TechnoClass::Techno_Draw_Object(void const * shapefile, int shapenum, int x, int y, WindowNumberType window) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; }
int TechnoClass::Distance(TechnoClass const * other) const { (void)other; return(0); }
int TechnoClass::Distance(RadioClass const * other) const { (void)other; return(0); }
int TechnoClass::Transmit_Message(RadioMessageType message, cnc_long param) { (void)message; (void)param; return(0); }
int RadioClass::Transmit_Message(RadioMessageType message, cnc_long param) { (void)message; (void)param; return(0); }
void RadioClass::Scatter(COORDINATE where, bool force) { (void)where; (void)force; }
void RadioClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }
int const UnitClass::BodyShape[32] = {0};
InfantryClass::InfantryClass(InfantryType type, HousesType house) : Class(0), Doing((DoType)0), StopDriverFrame(0), Fear(0) { (void)type; (void)house; RTTI = RTTI_INFANTRY; }
AircraftClass::AircraftClass(AircraftType type, HousesType house) : Class(0), Jitter(0), Altitude(0), AttacksRemaining(0), ReinforcementStart(0), SpeedAccum(0), SpeedAdd((MPHType)0) { (void)type; (void)house; RTTI = RTTI_AIRCRAFT; }
cnc_long HouseClass::Available_Money(void) const { return(Credits); }
void HouseClass::Spend_Money(unsigned money) { Credits -= (cnc_long)money; }
void HouseClass::Refund_Money(unsigned money) { Credits += (cnc_long)money; }
int HouseClass::Power_Fraction(void) const { return(0); }
void HouseClass::Adjust_Power(int adjust) { Power += adjust; }
void HouseClass::Adjust_Drain(int adjust) { Drain += adjust; }
int HouseClass::Adjust_Capacity(int adjust, bool inanger) { (void)inanger; Capacity += adjust; return((int)Capacity); }
bool HouseClass::Is_Ally(HousesType house) const { (void)house; return(false); }
bool HouseClass::Is_Ally(ObjectClass const * object) const { (void)object; return(false); }
void HouseClass::Recalc_Center(void) {}
void HouseClass::Check_Pertinent_Structures(void) {}
void HouseClass::Attacked(TechnoClass * techno) { (void)techno; }
void HouseClass::Tracking_Add(TechnoClass * techno) { (void)techno; }
void HouseClass::Tracking_Remove(TechnoClass * techno) { (void)techno; }
void HouseClass::Production_Begun(TechnoClass * techno) { (void)techno; }
TechnoTypeClass const * HouseClass::Suggest_New_Object(RTTIType objecttype) const { (void)objecttype; return(0); }
COORDINATE HouseClass::Find_Build_Location(BuildingClass * base) const { (void)base; return(0); }
bool IsTheaterShape = false;
CELL Adjacent_Cell(COORDINATE coord, DirType dir) { (void)dir; return(Coord_Cell(coord)); }
unsigned short Get_Build_Frame_Count(void const * dataptr) { (void)dataptr; return(1); }
int Facing_To_32(DirType facing) { return((int)facing * 8); }

void AbstractClass::Delete_This(void) { IsActive = 0; }
COORDINATE TechnoClass::Render_Coord(void) const { return(Coord); }
void TechnoClass::Draw_It(int x, int y, WindowNumberType window) { (void)x; (void)y; (void)window; }
bool TechnoClass::Mark(MarkType mark) { (void)mark; return(true); }
BulletClass * TechnoClass::Fire_At(TARGET target, int which) { (void)target; (void)which; return(0); }
int TechnoClass::Door_Stage(void) const { return(0); }
void TechnoClass::Techno_Draw_Object_Virtual(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, char const * shape_name) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)shape_name; }
short const * TechnoClass::Overlap_List(void) const { static short const list[] = {0,-1}; return(list); }
short const * TechnoClass::Occupy_List(void) const { static short const list[] = {0,-1}; return(list); }
void const * ObjectTypeClass::SelectShapes = 0;
bool BuildingTypeClass::Bib_And_Offset(SmudgeType & bib, CELL & cell) const { (void)bib; (void)cell; return(false); }
void MapClass::Pick_Up(CELL cell, ObjectClass * object) { (void)cell; (void)object; }
void MapClass::Place_Down(CELL cell, ObjectClass * object) { (void)cell; (void)object; }
void MapClass::Refresh_Cells(CELL cell, short const * list) { (void)cell; (void)list; }
ObjectClass * MapClass::GetCell(CELL cell) { (void)cell; return(0); }
void SmudgeClass::Disown(CELL cell) { (void)cell; }
void const * WarFactoryOverlay = 0;
WeaponTypeClass Weapons[64];
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * fadingdata, void const * ghostdata) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; }
int Lepton_To_Pixel(int lepton) { return(lepton); }

TechnoClass * RadioClass::Contact_With_Whom(void) const { return((TechnoClass *)Radio); }
bool MissionClass::Commence(void) { return(false); }
bool TechnoClass::Graphic_Logic(void) { return(false); }
bool TechnoClass::Graphic_Logic(bool forced) { (void)forced; return(false); }
void TechnoClass::AI(void) {}
int TechnoClass::Fetch_Rate(void) const { return(0); }
void TechnoClass::Set_Stage(int stage) { (void)stage; }
void TechnoClass::Set_Rate(int rate) { (void)rate; }
bool TechnoClass::Time_To_Redraw(void) const { return(false); }
void TechnoClass::Clear_Redraw_Flag(void) {}
bool TechnoClass::Is_Discovered_By_Player(HouseClass * house) const { (void)house; return(false); }
bool TechnoClass::Is_Owned_By_Player(void) const { return(false); }
void AnimClass::Attach_To(ObjectClass * object) { Object = object; }
void AnimClass::Attach_To(TechnoClass * object) { Object = object; }
int BuildingTypeClass::Repair_Cost(void) const { return(0); }
int BuildingTypeClass::Repair_Step(void) const { return(0); }
ObjectClass * OverlayTypeClass::Create_One_Of(HouseClass * house) const { (void)house; return(0); }
bool CellClass::Is_Visible(HouseClass * house) const { (void)house; return(false); }
unsigned Scenario = 0;
StructType SabotagedType = STRUCT_NONE;
int Dir_Facing(DirType dir) { return((int)dir); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }

void AbstractClass::Set_Active(void) { IsActive = 1; }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool force) { (void)damage; (void)distance; (void)warhead; (void)source; (void)force; return(RESULT_NONE); }
FootClass * TechnoClass::Detach_Object(void) { return(0); }
void TechnoClass::Assign_Target(TARGET target) { TarCom = target; }
bool TechnoClass::In_Range(TARGET target) const { (void)target; return(false); }
bool TechnoClass::In_Range(TARGET target, int unused) const { (void)target; (void)unused; return(false); }
TechnoClass * TechnoClass::As_Techno(TARGET target, bool check_active) { (void)target; (void)check_active; return(0); }
TechnoClass::TechnoClass(HousesType house) : ArchiveTarget(0), House(0), Cloak((CloakType)0), TarCom(0), SuspendedTarCom(0), Arm(0), Ammo(0), LineCount(0), LineFrame(0), LineMaxFrames(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0), ClassOf(0) { (void)house; static HouseClass stub_houses[HOUSE_COUNT]; if (house >= 0 && house < HOUSE_COUNT) { House = &stub_houses[(int)house]; House->ActLike = house; } }
void FootClass::Scatter(COORDINATE where, bool force) { (void)where; (void)force; }
DirType AircraftClass::Pose_Dir(void) const { return((DirType)0); }
void MapClass::Sight_From(HouseClass * house, CELL cell, int sightrange, bool fake) { (void)house; (void)cell; (void)sightrange; (void)fake; }
COORDINATE MapClass::Pixel_To_Coord(int x, int y) { return(XY_Coord(x, y)); }
TriggerClass * TriggerClass::As_Pointer(char const * name) { (void)name; return(0); }
void UnitTrackerClass::Increment_Unit_Total(int id) { (void)id; }
bool HouseClass::Flag_To_Win(void) { return(false); }
DynamicVectorClass<EventClass> OutList;
void Base_Is_Attacked(TechnoClass * source) { (void)source; }
COORDINATE Coord_Scatter(COORDINATE coord, int scatter) { (void)scatter; return(coord); }
COORDINATE Coord_Add(COORDINATE coord, cnc_long add) { return(coord + (COORDINATE)add); }
void Shake_The_Screen(int shakes, HousesType house) { (void)shakes; (void)house; }
bool TempleIoned = false;
bool GameActive = true;
void Player_Assign_Mission(MissionType mission, TARGET target) { (void)mission; (void)target; }
int Get_Mouse_X(void) { return(0); }
int Get_Mouse_Y(void) { return(0); }
AnimClass::AnimClass(AnimType type, COORDINATE coord, int loops, int delay) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { (void)type; (void)coord; (void)loops; (void)delay; RTTI = RTTI_ANIM; }

void TechnoClass::Assign_Destination(TARGET destination) { TarCom = destination; }
bool TechnoClass::Limbo(void) { IsInLimbo = 1; return(true); }
COORDINATE TechnoClass::Docking_Coord(void) const { return(Coord); }
TARGET TechnoClass::Greatest_Threat(ThreatType threat) const { (void)threat; return(TARGET_NONE); }
ActionType TechnoClass::What_Action(ObjectClass * object) const { (void)object; return(ACTION_NONE); }
ActionType TechnoClass::What_Action(CELL cell) const { (void)cell; return(ACTION_NONE); }
FireErrorType TechnoClass::Can_Fire(TARGET target, int which) const { (void)target; (void)which; return(FIRE_OK); }
bool TechnoClass::Captured(HouseClass * newowner) { (void)newowner; return(false); }
bool TechnoClass::Is_Techno(void) const { return(true); }
bool TechnoClass::Sell_Back(int control) { (void)control; return(false); }
bool TechnoClass::Is_Discovered_By_Player(void) const { return(false); }
void TechnoClass::Clicked_As_Target(HousesType house) { (void)house; }
void TechnoClass::Scatter(bool force) { (void)force; }
void DriveClass::Force_Track(int track, COORDINATE coord) { (void)track; (void)coord; }
void UnitClass::Set_Speed(int speed) { (void)speed; }
BulletTypeClass const & BulletTypeClass::As_Reference(BulletType type) { static BulletTypeClass ref; (void)type; return(ref); }
int BuildingTypeClass::Height(void) const { return(0); }
BaseNodeClass * BaseClass::Next_Buildable(StructType type) { (void)type; return(0); }
void MapClass::Add(RTTIType type, int id, bool captured) { (void)type; (void)id; (void)captured; }
bool CellClass::Is_Generally_Clear(void) const { return(false); }
bool HouseClass::Can_Build(StructType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(UnitType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(InfantryType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(AircraftType type, HousesType house) const { (void)type; (void)house; return(false); }
HouseClass * HouseClass::As_Pointer(HousesType house) { (void)house; return(0); }
void HouseClass::Harvested(int amount) { (void)amount; }
CELL Nearby_Location(TechnoClass const * techno) { (void)techno; return(0); }
CELL Adjacent_Cell(CELL cell, FacingType facing) { (void)facing; return(cell); }
DirType Direction(CELL cell) { (void)cell; return(DIR_N); }
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, TechnoTypeClass const * source_type, MissionType mission, TARGET target) { (void)house; (void)type; (void)source_type; (void)mission; (void)target; return(false); }
void Sidebar_Glyphx_Add(RTTIType type, int id, HouseClass * house, bool captured) { (void)type; (void)id; (void)house; (void)captured; }
COORDINATE As_Coord(TARGET target) { (void)target; return(0); }
bool Debug_Map = false;
int ShapeBufferSize = 4096;
int Fixed_To_Cardinal(int cardinal, int fixed) { (void)cardinal; (void)fixed; return(0); }

COORDINATE CellClass::Closest_Free_Spot(COORDINATE coord, bool fake) const { (void)fake; return(coord); }
bool CellClass::Incoming(int param, bool force) { (void)param; (void)force; return(false); }
bool CellClass::Incoming(COORDINATE coord, bool force, bool follow) { (void)coord; (void)force; (void)follow; return(false); }
UnitClass * CellClass::Cell_Unit(void) const { return((UnitClass *)OccupierPtr); }
InfantryClass * CellClass::Cell_Infantry(void) const { return((InfantryClass *)OccupierPtr); }
bool TechnoClass::Revealed(HouseClass * house) { (void)house; return(false); }
void TechnoClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
int TechnoClass::Refund_Amount(void) const { return(0); }
InfantryType TechnoClass::Crew_Type(void) const { return((InfantryType)0); }
void TechnoClass::Detach_All(bool all) { (void)all; }
void TechnoClass::Hidden(void) {}
MoveType TechnoClass::Can_Enter_Cell(CELL cell, FacingType facing) const { (void)cell; (void)facing; return(MOVE_OK); }
void TechnoClass::Record_The_Kill(TechnoClass * source) { (void)source; }
void TechnoClass::Do_Uncloak(void) {}
void TechnoClass::Open_Door(int a, int b) { (void)a; (void)b; }
void TechnoClass::Close_Door(int a, int b) { (void)a; (void)b; }
bool TechnoClass::Is_Door_Open(void) const { return(false); }
bool TechnoClass::Is_Door_Closed(void) const { return(true); }
int FootClass::Offload_Tiberium_Bail(void) { return(0); }
bool FootClass::Tiberium_Load(void) { return(false); }
int HouseClass::Tiberium_Fraction(void) const { return(0); }
void const * HouseClass::Remap_Table(bool blushing, bool fake) { (void)blushing; (void)fake; return(0); }
bool HouseClass::Abandon_Production(RTTIType type) { (void)type; return(false); }
int BuildingTypeClass::Max_Pips(void) const { return(0); }
short const * BuildingTypeClass::Occupy_List(bool standing) const { (void)standing; static short const list[] = {0,-1}; return(list); }
bool TechnoTypeClass::Who_Can_Build_Me(bool must_have_frame, bool must_have_power, HousesType house) const { (void)must_have_frame; (void)must_have_power; (void)house; return(false); }
COORDINATE Coord_Snap(COORDINATE coord) { return(coord); }
bool Is_Target_Aircraft(TARGET target) { (void)target; return(false); }
AircraftClass * As_Aircraft(TARGET target) { (void)target; return(0); }
void Speak(int vox) { (void)vox; }
short const * TechnoTypeClass::Occupy_List(bool standing) const { (void)standing; static short const list[] = {0,-1}; return(list); }
FootClass * TechnoClass::Attached_Object(void) const { return(0); }
void BuildingClass::Code_Pointers(void) {}
void BuildingClass::Decode_Pointers(void) {}
