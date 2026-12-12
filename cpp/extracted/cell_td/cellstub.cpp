#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The recorder definitions and global state for `cell.cpp` -- the Tiberian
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
int Distance(COORDINATE from, COORDINATE to) { int diff1 = Coord_Y(from) - Coord_Y(to); if (diff1 < 0) diff1 = -diff1; int diff2 = Coord_X(from) - Coord_X(to); if (diff2 < 0) diff2 = -diff2; if (diff1 > diff2) { return(diff1 + (diff2>>1)); } return(diff2 + (diff1>>1)); }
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



void BulletClass::Assign_Target(TARGET target) { TarCom = target; }
void AnimClass::Set_Owner(HousesType house) { OwnerHouse = house; }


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
InfantryClass::InfantryClass(InfantryType type, HousesType house) : Class(0), Doing((DoType)0), StopDriverFrame(0), Fear(0) { (void)type; (void)house; RTTI = RTTI_INFANTRY; }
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
unsigned Scenario = 0;
StructType SabotagedType = STRUCT_NONE;
FacingType Dir_Facing(DirType dir) { return((FacingType)(dir >> 5)); }
ObjectClass * As_Object(TARGET target) { (void)target; return(0); }

void AbstractClass::Set_Active(void) { IsActive = 1; }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool force) { (void)damage; (void)distance; (void)warhead; (void)source; (void)force; return(RESULT_NONE); }
FootClass * TechnoClass::Detach_Object(void) { return(0); }
void TechnoClass::Assign_Target(TARGET target) { TarCom = target; }
bool TechnoClass::In_Range(TARGET target) const { (void)target; return(false); }
bool TechnoClass::In_Range(TARGET target, int unused) const { (void)target; (void)unused; return(false); }
TechnoClass * TechnoClass::As_Techno(TARGET target, bool check_active) { (void)target; (void)check_active; return(0); }
TechnoClass::TechnoClass(HousesType house) : ArchiveTarget(0), House(0), Cloak((CloakType)0), TarCom(0), SuspendedTarCom(0), Arm(0), Ammo(0), LineCount(0), LineFrame(0), LineMaxFrames(0), PurchasePrice(0), IsDiscoveredByPlayerMask(0), ClassOf(0) { (void)house; static HouseClass stub_houses[HOUSE_COUNT]; if (house >= 0 && house < HOUSE_COUNT) House = &stub_houses[(int)house]; }
void FootClass::Scatter(COORDINATE where, bool force) { (void)where; (void)force; }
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
AnimClass::AnimClass(AnimType type, COORDINATE coord, unsigned char timedelay, char loop, bool alt) : Object(0), SortTarget(0), OwnerHouse(HOUSE_NONE), Loops(0), VisibleFlags(0), Class(0), Delay(0), Accum(0), VirtualAnim(0), KillTime(0) { (void)type; (void)coord; (void)timedelay; (void)loop; (void)alt; RTTI = RTTI_ANIM; }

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
BulletTypeClass const & BulletTypeClass::As_Reference(BulletType type) { static BulletTypeClass ref; (void)type; return(ref); }
int BuildingTypeClass::Height(void) const { return(0); }
BaseNodeClass * BaseClass::Next_Buildable(StructType type) { (void)type; return(0); }
void MapClass::Add(RTTIType type, int id, bool captured) { (void)type; (void)id; (void)captured; }
bool HouseClass::Can_Build(StructType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(UnitType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(InfantryType type, HousesType house) const { (void)type; (void)house; return(false); }
bool HouseClass::Can_Build(AircraftType type, HousesType house) const { (void)type; (void)house; return(false); }
HouseClass * HouseClass::As_Pointer(HousesType house) { static HouseClass stub_houses[HOUSE_COUNT]; if (house >= 0 && house < HOUSE_COUNT) return(&stub_houses[(int)house]); return(0); }
void HouseClass::Harvested(int amount) { (void)amount; }
CELL Nearby_Location(TechnoClass const * techno) { (void)techno; return(0); }
CELL Adjacent_Cell(CELL cell, FacingType facing) { return((CELL)(cell + AdjacentCell[(int)facing])); }
DirType Direction(CELL cell) { (void)cell; return(DIR_N); }
bool Create_Special_Reinforcement(HouseClass * house, TechnoTypeClass const * type, TechnoTypeClass const * source_type, MissionType mission, TARGET target) { (void)house; (void)type; (void)source_type; (void)mission; (void)target; return(false); }
void Sidebar_Glyphx_Add(RTTIType type, int id, HouseClass * house, bool captured) { (void)type; (void)id; (void)house; (void)captured; }
COORDINATE As_Coord(TARGET target) { (void)target; return(0); }
bool Debug_Map = false;
int ShapeBufferSize = 4096;
int Fixed_To_Cardinal(int cardinal, int fixed) { (void)cardinal; (void)fixed; return(0); }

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

/* ---- unit_td recorder additions: fixed answers, both sides alike ---- */
bool AllowVoice = false;
bool SpecialFlag = false;
COORDINATE const StoppingCoordAbs[5] = { 0x00800080L, 0x00400040L, 0x004000C0L, 0x00C00040L, 0x00C000C0L };
GroundTypeRecorder Ground;
WarheadTypeClass Warheads[64];
int const TechnoClass::BodyShape[32] = {0};
int const UnitTypeClass::WakeShapes[32] = {0};

void CargoClass::Debug_Dump(MonoClass * mono) { (void)mono; }
void const * MixFileClass::Retrieve(char const * name) { (void)name; return(0); }
void MissionClass::Debug_Dump(MonoClass * mono) const { (void)mono; }
MissionType MissionClass::Mission_From_Name(char const * name) { (void)name; return(MISSION_NONE); }
char const * MissionClass::Mission_Name(MissionType mission) { (void)mission; return(""); }
int MissionClass::Mission_Attack(void) { return(0); }
int MissionClass::Mission_Unload(void) { return(0); }
int MissionClass::Mission_Guard(void) { return(0); }
int MissionClass::Mission_Harvest(void) { return(0); }
int MissionClass::Mission_Hunt(void) { return(0); }
int MissionClass::Mission_Enter(void) { return(0); }
int MissionClass::Mission_Move(void) { return(0); }
TechnoTypeClass const & ObjectClass::Class_Of(void) const { static TechnoTypeClass dummy; return(dummy); }
void ObjectClass::Mark(MarkType mark) { (void)mark; }
MoveType ObjectClass::Can_Enter_Cell(CELL cell, FacingType facing) const { (void)cell; (void)facing; return(MOVE_OK); }
void TechnoClass::Unselect(void) {}
void TechnoClass::Attach(ObjectClass * techno) { (void)techno; }
bool TechnoClass::Is_Selected_By_Player(void) const { return(false); }
VisualType TechnoClass::Visual_Character(bool raw) const { (void)raw; return(VISUAL_NORMAL); }
void TechnoClass::Kill_Cargo(TechnoClass * source) { (void)source; }
int TechnoClass::Distance(AbstractClass const * other) const { (void)other; return(0); }
int TechnoClass::Transmit_Message(RadioMessageType message, cnc_long param, RadioClass * source) { (void)message; (void)param; (void)source; return(RADIO_ROGER); }
BuildingClass * TechnoClass::As_Building(TARGET target, bool check_active) { (void)target; (void)check_active; return(0); }
bool TechnoClass::Is_Door_Opening(void) const { return(false); }
int TechnoClass::Rearm_Delay(bool forced) const { (void)forced; return(0); }
bool TechnoClass::Can_Player_Fire(void) const { return(false); }
BuildingClass * TechnoClass::Find_Docking_Bay(StructType type, bool check) const { (void)type; (void)check; return(0); }
bool FootClass::Is_Infantry(void) const { return(false); }
void FootClass::Look(bool incremental) { (void)incremental; }
void FootClass::Select(void) {}
void FootClass::Do_Shimmer(void) {}
void FootClass::Do_Turn(DirType dir) { (void)dir; }
int FootClass::How_Many(void) const { return(0); }
void FootClass::Exit_Map(void) {}
void FootClass::Overrun_Square(CELL cell, bool threaten) { (void)cell; (void)threaten; }
COORDINATE FootClass::Head_To_Coord(void) const { return(HeadToCoord); }
void FootClass::Mark_Track(COORDINATE coord, MarkType mark) { (void)coord; (void)mark; }
void FootClass::Set_Speed(int speed) { (void)speed; }
bool FootClass::Tiberium_Load(void) const { return(false); }
void TarComClass::Active_Click_With(ActionType action, ObjectClass * object) { (void)action; (void)object; }
void TarComClass::Active_Click_With(ActionType action, CELL cell) { (void)action; (void)cell; }
void TarComClass::Player_Assign_Mission(MissionType mission, TARGET target, TARGET destination) { (void)mission; (void)target; (void)destination; }
void TarComClass::Per_Cell_Process(bool center) { (void)center; }
bool TarComClass::Can_Player_Move(void) const { return(false); }
bool TarComClass::Start_Driver(COORDINATE & coord) { (void)coord; return(false); }
bool TarComClass::Stop_Driver(void) { return(false); }
void TarComClass::Stun(void) {}
void const * TarComClass::Remap_Table(void) { return(0); }
TARGET TarComClass::Target_Something_Nearby(ThreatType threat) { (void)threat; return(TARGET_NONE); }
bool HouseClass::Flag_Attach(TechnoClass * techno) { (void)techno; return(false); }
bool HouseClass::Flag_Attach(CELL cell) { (void)cell; return(false); }
bool HouseClass::Flag_Remove(TARGET target, bool all) { (void)target; (void)all; return(false); }
void HouseClass::Flag_To_Die(void) {}
CELL MapClass::Calculated_Cell(SourceType source, HousesType house) const { (void)source; (void)house; return(0); }
bool MapClass::Coord_To_Pixel(COORDINATE coord, int & x, int & y) const { (void)coord; x = 0; y = 0; return(false); }
int UnitTypeClass::Max_Passengers(void) const { return(0); }
void const * UnitTypeClass::Get_Image_Data(void) const { return(ImageData); }
BuildingClass::BuildingClass(StructType type, HousesType house) : TechnoClass(), Class(0), Factory(0), ActLike(house), BState((BStateType)0), QueueBState((BStateType)0), WhoLastHurtMe(HOUSE_NONE), WhomToRepay(0), LastStrength(0) { (void)type; RTTI = RTTI_BUILDING; }
bool BuildingClass::operator==(StructType type) const { return(Class && Class->Type == type); }
bool BuildingClass::operator!=(StructType type) const { return(!(*this == type)); }
COORDINATE BuildingClass::Nearby_Location(TechnoClass * techno) const { (void)techno; return(0); }
bool BuildingClass::Unlimbo(COORDINATE coord) { (void)coord; return(false); }
void UnitClass::Code_Pointers(void) {}
void UnitClass::Decode_Pointers(void) {}
DirType Direction(ObjectClass const * object) { (void)object; return(DIR_N); }
CELL Adjacent_Cell(COORDINATE coord, FacingType facing) { (void)coord; (void)facing; return(0); }
int Explosion_Damage(COORDINATE coord, int damage, TechnoClass * source, WarheadType warhead) { (void)coord; (void)damage; (void)source; (void)warhead; return(0); }
void Sound_Effect(int sound, int volume, int priority) { (void)sound; (void)volume; (void)priority; }
COORDINATE XYP_Coord(int x, int y) { return((COORDINATE)((x << 8) | (y & 0xFF))); }
int Dir_Diff(DirType from, DirType to) { (void)from; (void)to; return(0); }
DirType Direction8(COORDINATE from, COORDINATE to) { (void)from; (void)to; return(DIR_N); }
int Sim_Random_Pick(int min, int max) { (void)max; return(min); }
short const * Coord_Spillage_List(COORDINATE coord, int size) { (void)coord; (void)size; static short const list[1] = { -1 }; return(list); }
void Death_Announcement(TechnoClass * source) { (void)source; }
int Get_Build_Frame_Height(void const * dataptr) { (void)dataptr; return(0); }
void CC_Draw_Shape(ObjectClass const * object, char const * name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * fadingdata, int ghostdata, int remapcolor) { (void)object; (void)name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; (void)remapcolor; }

/* ---- aircraft_td recorder additions: fixed answers, both sides alike ---- */
unsigned DisplayClass::IsToRedraw = 0;
CELL Waypoint[WAYPT_COUNT];
int const UnitClass::BodyShape[32] = {0};
UnitClass::UnitClass(UnitType type, HousesType house) : Flagged(house) { (void)type; RTTI = RTTI_UNIT; }
bool UnitClass::operator==(UnitType type) const { (void)type; return(false); }
int ObjectClass::Weapon_Range(int which) const { (void)which; return(0); }
int ObjectClass::Distance(TARGET target) const { (void)target; return(0); }
int ObjectClass::Distance(COORDINATE coord) const { (void)coord; return(0); }
void ObjectClass::Look(bool incremental) { (void)incremental; }
int TechnoClass::Distance(TARGET target) const { (void)target; return(0); }
int TechnoClass::Distance(COORDINATE coord) const { (void)coord; return(0); }
CELL TechnoClass::Find_Exit_Cell(TechnoClass const * techno) const { (void)techno; return(0); }
void TechnoClass::Death_Announcement(TechnoClass const * source) const { (void)source; }
void FootClass::Stun(void) {}
void FootClass::Active_Click_With(ActionType action, ObjectClass * object) { (void)action; (void)object; }
void FootClass::Active_Click_With(ActionType action, CELL cell) { (void)action; (void)cell; }
int FootClass::Mission_Guard_Area(void) { return(0); }
short const * AircraftTypeClass::Overlap_List(void) const { static short const list[] = {0,-1}; return(list); }
int AircraftTypeClass::Max_Passengers(void) const { return(0); }
int AircraftTypeClass::Max_Pips(void) const { return(0); }
void MapClass::Remove(ObjectClass * object, LayerType layer) { (void)object; (void)layer; }
void MapClass::Submit(ObjectClass const * object, LayerType layer) { (void)object; (void)layer; }
bool MapClass::In_View(CELL cell) { (void)cell; return(false); }
void Move_Point(short & x, short & y, DirType dir, unsigned short distance) { (void)x; (void)y; (void)dir; (void)distance; }
COORDINATE As_Movement_Coord(TARGET target) { (void)target; return(0); }
bool Queue_Mission(TARGET whom, MissionType mission, TARGET target, TARGET destination) { (void)whom; (void)mission; (void)target; (void)destination; return(false); }
void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, int flags, void const * fadingdata, void const * ghostdata) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; }
void FlyClass::Fly_Speed(int speed, MPHType maximum) { (void)speed; (void)maximum; }
ImpactType FlyClass::Physics(COORDINATE & coord, DirType facing) { (void)coord; (void)facing; return(IMPACT_NONE); }
void FlyClass::Code_Pointers(void) {}
void FlyClass::Decode_Pointers(void) {}
void const * AircraftTypeClass::LRotorData = 0;
void const * AircraftTypeClass::RRotorData = 0;

/* ---- cell_td recorder additions: fixed answers, both sides alike ---- */
TemplateTypeClass TemplateTypes[TEMPLATE_COUNT];
SmudgeTypeClass SmudgeTypes[SMUDGE_COUNT];
TriggerClass * CellTriggers[MAP_CELL_TOTAL];
CELL const AdjacentCell[8] = { -64, -63, 1, 65, 64, 63, -1, -65 };
int CrateCount = 0;
bool CrateMaker = false;
int CrateTimer = 0;
bool Debug_Icon = false;
bool Debug_Threat = false;
int FontXSpacing = 0;
GraphicBufferClass * LogicPage = &HiddenPage;

void HouseClass::Add_Nuke_Piece(void) {}
void HouseClass::Adjust_Threat(int region, int threat) { (void)region; (void)threat; }
void ObjectClass::Do_Shimmer(void) {}
void ObjectClass::Scatter(COORDINATE where, bool force, bool follow) { (void)where; (void)force; (void)follow; }
void GraphicBufferClass::Fill_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicBufferClass::Draw_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicBufferClass::Draw_Stamp(void const * shapefile, int shapenum, int x, int y, void const * fadingdata, WindowNumberType window) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)fadingdata; (void)window; }
void GraphicBufferClass::Remap(int x1, int y1, int x2, int y2, void const * remap) { (void)x1; (void)y1; (void)x2; (void)y2; (void)remap; }
void Fancy_Text_Print(char const * text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...) { (void)text; (void)x; (void)y; (void)fore; (void)back; (void)flag; }
void OverlayTypeClass::Create_And_Place(CELL cell) const { (void)cell; }
void InfantryTypeClass::Create_And_Place(CELL cell, HousesType house) const { (void)cell; (void)house; }
void SmudgeTypeClass::Draw_It(int x, int y, int frame) const { (void)x; (void)y; (void)frame; }
bool MapClass::Is_Cell_Flagged(CELL cell) { (void)cell; return(false); }
void MapClass::Radar_Pixel(CELL cell) { (void)cell; }
int MapClass::Cell_Region(CELL cell) { (void)cell; return(0); }
void MapClass::Map_Cell(CELL cell, HouseClass * house, bool set) { (void)cell; (void)house; (void)set; }

/* `FUNCTION.H`'s inline `Cell_Number`, supplied for the shipped class. */
CELL CellClass::Cell_Number(void) const { return(Map.ID(this)); }

/* `IOMAP.CPP` persistence bodies live outside this unit; empty recorders. */
bool CellClass::Should_Save(void) const { return(false); }
bool CellClass::Save(FileClass & file) { (void)file; return(false); }
bool CellClass::Load(FileClass & file) { (void)file; return(false); }
void CellClass::Code_Pointers(void) {}
void CellClass::Decode_Pointers(void) {}

/* ---- cell_td MapClass cell storage (complete type via cell.h) ---- */
CellClass * MapClass::Ensure_Cells(void) { if (!Cells) Cells = new CellClass[4096]; return(Cells); }
CellClass & MapClass::operator[](CELL cell) { return(Ensure_Cells()[(unsigned short)cell]); }
CellClass const & MapClass::operator[](CELL cell) const { return(const_cast<MapClass *>(this)->Ensure_Cells()[(unsigned short)cell]); }
CellClass & MapClass::operator[](int cell) { return(Ensure_Cells()[cell]); }
CellClass const & MapClass::operator[](int cell) const { return(const_cast<MapClass *>(this)->Ensure_Cells()[cell]); }
int MapClass::ID(CellClass const * cell) const { return(Cells ? (int)(cell - Cells) : -1); }
bool ObjectClass::Revealed(HouseClass * house) { (void)house; return(false); }
int MPlayerBases = 0;
