// Recorder/config TU for the foot_td closure (based on technostub.cpp).
// The recorder definitions and global state for `house.cpp` -- the Tiberian
// Dawn copy. This translation unit is the harness's second TU and is not
// translated; the Rust side carries the same recorders in `lib.rs`.
#include "drivestub.h"

long Frame = 0;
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


TeamTypeClass const * TeamTypeClass::Suggested_New_Team(HouseClass * house, unsigned long uscan, unsigned long iscan, bool alertcheck) { (void)house; (void)uscan; (void)iscan; (void)alertcheck; return(0); }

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

// ---------------------------------------------------------------------------
// Recorder definitions for the surface `techno.cpp` reaches beyond the
// house closure (same fixed answers on both sides of the harness).
// ---------------------------------------------------------------------------

int WindowList[][8] = {{0}};
GraphicViewPortClass * LogicPage = 0;
bool Debug_Map = false;
bool AllowVoice = false;
bool Debug_Unshroud = false;
SpecialDialogType SpecialDialog = SDLG_NONE;
KeyboardClass Keyboard;
bool Keyboard::Down(KeyNumType key) { (void)key; return(false); }
bool KeyboardClass::Down(KeyNumType key) { (void)key; return(false); }
SelectedObjectsType CurrentObject;
WeaponTypeClass const Weapons[WEAPON_COUNT] = {};
WarheadTypeClass const Warheads[WARHEAD_COUNT] = {};
void const * ObjectTypeClass::PipShapes = 0;

void MonoClass::Set_Cursor(int x, int y) { (void)x; (void)y; }
void MonoClass::Printf(char const * fmt, ...) { (void)fmt; }
void MonoClass::Text_Print(char const * text, int x, int y) { (void)text; (void)x; (void)y; }
void StageClass::Debug_Dump(MonoClass *mono) const { (void)mono; }
void FlasherClass::Debug_Dump(MonoClass *mono) const { (void)mono; }
bool FlasherClass::Process(void) { return(false); }
void FlasherClass::Code_Pointers(void) {}
void FlasherClass::Decode_Pointers(void) {}
unsigned int FlasherClass::Get_Flashing_Flags(void) const { return(0); }
void CargoClass::Debug_Dump(MonoClass *mono) const { (void)mono; }
FootClass * CargoClass::Attached_Object(void) const { return(CargoHold); }
FootClass * CargoClass::Detach_Object(void) { FootClass * hold = CargoHold; CargoHold = 0; Quantity = 0; return(hold); }
void CargoClass::Attach(FootClass * object) { CargoHold = object; Quantity = object ? 1 : 0; }
void CargoClass::Code_Pointers(void) {}
void CargoClass::Decode_Pointers(void) {}
DoorClass::DoorClass(void) : Stages(0), State(IS_CLOSED), IsToRedraw(0) {}
void DoorClass::AI(void) {}
int DoorClass::Door_Stage(void) const { return(Control.Fetch_Stage()); }
bool DoorClass::Open_Door(int rate, int stages) { (void)rate; (void)stages; return(false); }
bool DoorClass::Close_Door(int rate, int stages) { (void)rate; (void)stages; return(false); }
bool DoorClass::Is_Ready_To_Open(void) { return(false); }

AbstractTypeClass::AbstractTypeClass(int name, char const * ini) : Name(name), RTTI(RTTI_NONE) { if (ini) strncpy(IniName, ini, sizeof(IniName) - 1); IniName[sizeof(IniName) - 1] = '\0'; }
ObjectTypeClass::ObjectTypeClass(bool is_sentient, bool is_flammable, bool is_crushable, bool is_stealthy, bool is_selectable, bool is_legal_target, bool is_insignificant, bool is_immune, int fullname, char const *name, ArmorType armor, unsigned short strength)
	: AbstractTypeClass(fullname, name), IsCrushable(is_crushable ? 1 : 0), IsStealthy(is_stealthy ? 1 : 0), IsSelectable(is_selectable ? 1 : 0), IsLegalTarget(is_legal_target ? 1 : 0), IsInsignificant(is_insignificant ? 1 : 0), IsImmune(is_immune ? 1 : 0), IsFlammable(is_flammable ? 1 : 0), IsSentient(is_sentient ? 1 : 0), Armor(armor), MaxStrength(strength), ImageData(0), RadarIcon(0) {}
int ObjectTypeClass::Max_Pips(void) const { return(0); }
void ObjectTypeClass::Dimensions(int &width, int &height) const { width = 0; height = 0; }
int ObjectTypeClass::Cost_Of(void) const { return(0); }
int ObjectTypeClass::Time_To_Build(HousesType house) const { (void)house; return(0); }
short const * ObjectTypeClass::Occupy_List(bool placement) const { (void)placement; return(0); }
short const * ObjectTypeClass::Overlap_List(void) const { return(0); }
BuildingClass * ObjectTypeClass::Who_Can_Build_Me(bool intheory, bool legal, HousesType house) const { (void)intheory; (void)legal; (void)house; return(0); }
void const * ObjectTypeClass::Get_Cameo_Data(void) const { return(0); }
BulletTypeClass const & BulletTypeClass::As_Reference(BulletType type) { (void)type; static BulletTypeClass bullet; return(bullet); }
int BuildingTypeClass::Legal_Placement(CELL pos) const { (void)pos; return(0); }
int BuildingTypeClass::Width(void) const { return(0); }
int BuildingTypeClass::Height(void) const { return(0); }

HouseClass * HouseClass::As_Pointer(HousesType house) { (void)house; return(PlayerPtr); }
bool HouseClass::Is_Ally(HousesType house) const { (void)house; return(false); }
bool HouseClass::Is_Ally(HouseClass const * house) const { (void)house; return(false); }
bool HouseClass::Is_Ally(ObjectClass const * object) const { (void)object; return(false); }
unsigned char const * HouseClass::Remap_Table(bool blushing, bool unit) const { (void)blushing; (void)unit; static unsigned char const table[256] = {0}; return(table); }
long HouseClass::Available_Money(void) const { return(0); }
void HouseClass::Spend_Money(unsigned money) { (void)money; }
int HouseClass::Power_Fraction(void) const { return(0); }
void HouseClass::Tracking_Remove(TechnoClass const * techno) { (void)techno; }
void HouseClass::Tracking_Add(TechnoClass const * techno) { (void)techno; }

ResultType ObjectClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source) { (void)damage; (void)distance; (void)warhead; (void)source; return(RESULT_NONE); }
void ObjectClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
bool ObjectClass::Mark(MarkType mark) { (void)mark; return(false); }
bool ObjectClass::Revealed(HouseClass * house) { (void)house; return(false); }
bool ObjectClass::Select(bool allow_mixed) { (void)allow_mixed; return(false); }
void ObjectClass::Look(bool incremental) { (void)incremental; }
FireDataType ObjectClass::Fire_Data(int which) const { (void)which; FireDataType data; data.Center = Coord; data.Distance = 0; return(data); }
COORDINATE ObjectClass::Fire_Coord(int which) const { (void)which; return(Coord); }
unsigned ObjectClass::Health_Ratio(void) const { return(Strength > 0 ? 0x100 : 0); }
void ObjectClass::Detach_All(bool all) { (void)all; }
bool ObjectClass::Is_Techno(void) const { return(false); }
int ObjectClass::Weapon_Range(int which) const { (void)which; return(0); }
int ObjectClass::Distance(TARGET target) const { (void)target; return(0); }
int ObjectClass::Distance(COORDINATE coord) const { return(::Distance(Coord, coord)); }
int ObjectClass::Distance(CELL cell) const { (void)cell; return(0); }
int ObjectClass::Distance(AbstractClass const * object) const { (void)object; return(0); }
COORDINATE ObjectClass::Target_Coord(void) const { return(Coord); }
COORDINATE ObjectClass::Docking_Coord(void) const { return(Coord); }
bool ObjectClass::Commence(void) { return(false); }
bool ObjectClass::Can_Capture(void) const { return(false); }
MoveType ObjectClass::Can_Enter_Cell(CELL cell, FacingType facing) const { (void)cell; (void)facing; return(MOVE_OK); }
bool ObjectClass::Is_Selected_By_Player(void) const { return(false); }
void ObjectClass::Unselect_All_Players(void) {}

void MissionClass::AI(void) {}
void MissionClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { Mission = mission; SuspendedMission = mission; (void)tarcom; (void)navcom; }
bool MissionClass::Restore_Mission(void) { return(false); }

RadioMessageType RadioClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param) { (void)from; (void)message; (void)param; return(RADIO_STATIC); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, long & param, RadioClass * to) { (void)message; (void)param; (void)to; return(RADIO_STATIC); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message, RadioClass * to) { (void)message; (void)to; return(RADIO_STATIC); }
RadioMessageType RadioClass::Transmit_Message(RadioMessageType message) { (void)message; return(RADIO_STATIC); }
void RadioClass::Debug_Dump(MonoClass *mono) const { (void)mono; }

bool TechnoClass::Is_Selected_By_Player(void) const { return(false); }
BuildingClass * As_Building(TARGET target) { (void)target; return(0); }
ObjectClass * As_Object(TARGET target, bool check_active) { (void)check_active; (void)target; return(0); }
int Distance(CELL coord1, CELL coord2) { (void)coord1; (void)coord2; return(0); }
unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed) { (void)fixed; return(base); }
FacingType Dir_Facing(DirType facing) { return (FacingType)(((unsigned char)(facing+0x10)&0xFF)>>5); }
void CC_Draw_Line(int x, int y, int x1, int y1, unsigned char color, int frame, WindowNumberType window) { (void)x; (void)x1; (void)y; (void)y1; (void)color; (void)frame; (void)window; }
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata) { (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; }
void CC_Draw_Shape(ObjectClass *object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, int scale, int width, int height) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; (void)scale; (void)width; (void)height; }
void CC_Draw_Shape(ObjectClass *object, const char *shape_file_name, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, char override_owner) { (void)object; (void)shape_file_name; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; (void)override_owner; }
void CC_Draw_Pip(ObjectClass *object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata) { (void)object; (void)shapefile; (void)shapenum; (void)x; (void)y; (void)window; (void)flags; (void)fadingdata; (void)ghostdata; }
void GraphicViewPortClass::Remap(int x1, int y1, int x2, int y2, unsigned char const * remap) { (void)x1; (void)y1; (void)x2; (void)y2; (void)remap; }
void GraphicViewPortClass::Draw_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicViewPortClass::Draw_Line(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color) { (void)x1; (void)y1; (void)x2; (void)y2; (void)color; }
void MapClass::Coord_To_Pixel(COORDINATE coord, int & x, int & y) const { (void)coord; x = 0; y = 0; }
void MapClass::Player_Names(bool redraw) { (void)redraw; }
bool MapClass::Is_Player_Names(void) const { return(false); }
void MapClass::Sight_From(HouseClass *house, CELL cell, int sightrange, bool incremental) { (void)house; (void)cell; (void)sightrange; (void)incremental; }
bool CellClass::Is_Visible(HousesType house) const { (void)house; return(false); }
bool CellClass::Is_Visible(HouseClass *player) const { (void)player; return(false); }
bool CellClass::Is_Generally_Clear(bool ignore_cloaked) const { (void)ignore_cloaked; return(false); }
bool CellClass::Is_Clear_To_Move(bool ignoreinfantry, bool ignorevehicles) const { (void)ignoreinfantry; (void)ignorevehicles; return(false); }
ObjectClass * CellClass::Cell_Occupier(void) const { return(OccupierPtr); }
bool CellClass::Is_Mapped(HousesType house) const { (void)house; return(false); }
bool CellClass::Is_Mapped(HouseClass *player) const { (void)player; return(false); }
void UnitTrackerClass::Increment_Unit_Total(int unit_type) { Increment_Unit_Total(unit_type, 1); }
void TeamClass::Suspend_Teams(int priority) { (void)priority; }
void AnimClass::Attach_To(ObjectClass *obj) { Object = obj; }
bool TriggerClass::Spring(EventType event, ObjectClass * object) { (void)event; (void)object; return(false); }
SmudgeClass::SmudgeClass(SmudgeType type, COORDINATE pos, HousesType house) : Class(0) { (void)type; Coord = pos; (void)house; }
UnitClass::operator UnitType(void) const { return(UNIT_NONE); }
AircraftClass::operator AircraftType(void) const { return(AIRCRAFT_NONE); }
bool Queue_Mission(TARGET whom, MissionType mission) { (void)whom; (void)mission; return(false); }
bool Queue_Mission(TARGET whom, MissionType mission, TARGET target, TARGET destination) { (void)whom; (void)mission; (void)target; (void)destination; return(false); }

bool DLL_Export_Get_Input_Key_State(KeyNumType key) { (void)key; return(false); }
short const * TechnoTypeClass::Occupy_List(bool standing) const { (void)standing; return(0); }

/* ---- foot_td recorders -------------------------------------------------- */
bool GameActive = false;
bool SpecialFlag = false;
int MPlayerBlitz = 0;
int MPlayerBases = 0;
FootOutList OutList;

struct CNC_DriveTd_Record {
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
	unsigned MapPixelCoord_Return;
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
	int TriggerSpring_Return;
	int TeamRemove_Calls;
	int TeamRemove_LastObjNonNull;
	int TeamRemove_LastTypeIndex;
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
	unsigned OutListAdd_LastCoord;
	long OutListAdd_LastData;
	int OverlapList_Calls;
	int TargetLegal_Calls;
	int TargetLegal_Last;
	int TargetLegal_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int Speak_LastHouseNonNull;
	unsigned Speak_LastCoord;
	int AsTargetCell_Calls;
	int AsTargetCell_Last;
	int AsTargetCoord_Calls;
	unsigned AsTargetCoord_Last;
	int AsTechno_Calls;
	int AsTechno_Last;
	int AsCoord_Calls;
	int AsCoord_Last;
	int AsCell_Calls;
	int AsCell_Last;
	int CellObject_Calls;
	int Shimmer_Calls;
	int Incoming_Calls;
	unsigned Incoming_LastThreat;
	int Incoming_LastForced;
	int RecordKill_Calls;
	int RecordKill_LastObjNonNull;
	int ObjLimbo_Calls;
	int OverlayCreate_Calls;
	int OverlayCreate_LastType;
	int OverlayCreate_LastCell;
	int FootApproach_Calls;
};

static CNC_DriveTd_Record Record = { 0,0, 0,0,0, 0,0,0, 0,0,0, 0,0,0,0, 0,0,0,1, 0,0, 0,0,0,1, 0,0,-1, 0,0,0,0, 0,1, 0,1, 0, 0,0, 0,0,0,0, 0,0, 0,0, 0,0,0,0,0,0, 0,0,0, 0,0,0,0, 0,0, 0,0, 0,0, 0,0, 0,0, 0,0,0,0,0, 0,0, 0, 0,0,0, 0 };

extern "C" {
const CNC_DriveTd_Record *CNC_DriveTd_Record_Get(void) { return &Record; }
void CNC_DriveTd_Record_Reset(void) {
	CNC_DriveTd_Record fresh = { 0,0, 0,0,0, 0,0,0, 0,0,0, 0,0,0,0, 0,0,0,1, 0,0, 0,0,0,1, 0,0,-1, 0,0,0,0, 0,1, 0,1, 0, 0,0, 0,0,0,0, 0,0, 0,0, 0,0,0,0,0,0, 0,0,0, 0,0,0,0, 0,0, 0,0, 0,0, 0,0, 0,0, 0,0,0,0,0, 0,0, 0, 0,0,0, 0 };
	Record = fresh;
}
void CNC_DriveTd_Set_Frame(long v) { Frame = v; }
void CNC_DriveTd_Set_GameActive(int v) { GameActive = v != 0; }
void CNC_DriveTd_Set_SpecialFlag(int v) { SpecialFlag = v != 0; }
void CNC_DriveTd_Set_MPlayerBlitz(int v) { MPlayerBlitz = v; }
void CNC_DriveTd_Set_MPlayerBases(int v) { MPlayerBases = v; }
void CNC_DriveTd_Set_MapPixelCoord_Return(unsigned v) { Record.MapPixelCoord_Return = v; }
void CNC_DriveTd_Set_GoodieCheck_Return(int v) { Record.GoodieCheck_Return = v; }
void CNC_DriveTd_Set_GetTrigger_ReturnNonNull(int v) { Record.GetTrigger_ReturnNonNull = v; }
void CNC_DriveTd_Set_TriggerSpring_Return(int v) { Record.TriggerSpring_Return = v; }
void CNC_DriveTd_Set_TechnoLimbo_Return(int v) { Record.TechnoLimbo_Return = v; }
void CNC_DriveTd_Set_TechnoCanDemolish_Return(int v) { Record.TechnoCanDemolish_Return = v; }
void CNC_DriveTd_Set_IRandom_Return(int v) { Record.IRandom_Return = v; }
void CNC_DriveTd_Set_MouseX_Return(int v) { Record.MouseX_Return = v; }
void CNC_DriveTd_Set_MouseY_Return(int v) { Record.MouseY_Return = v; }
void CNC_DriveTd_Set_TargetLegal_Return(int v) { Record.TargetLegal_Return = v; }
void *CNC_DriveTd_GetTrigger_Ptr(void);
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
bool CellClass::Goodie_Check(FootClass * object, bool check_steel)
{
	Record.GoodieCheck_Calls++;
	Record.GoodieCheck_LastObjNonNull = object != 0;
	Record.GoodieCheck_LastSteel = check_steel ? 1 : 0;
	return Record.GoodieCheck_Return != 0;
}
TriggerClass * CellClass::Get_Trigger(void) const
{
	Record.GetTrigger_Calls++;
	Record.GetTrigger_ReturnNonNull = Record.GetTrigger_ReturnNonNull;
	return Record.GetTrigger_ReturnNonNull ? (TriggerClass *)CNC_DriveTd_GetTrigger_Ptr() : 0;
}
static TriggerClass DummyTrigger;
void *CNC_DriveTd_GetTrigger_Ptr(void) { return &DummyTrigger; }
bool TriggerClass::Spring(EventType event, CELL cell)
{
	Record.TriggerSpring_Calls++;
	Record.TriggerSpring_LastEvent = (int)event;
	Record.TriggerSpring_LastCell = (int)cell;
	return Record.TriggerSpring_Return != 0;
}
void TeamClass::Remove(FootClass * foot, int typeindex)
{
	Record.TeamRemove_Calls++;
	Record.TeamRemove_LastObjNonNull = foot != 0;
	Record.TeamRemove_LastTypeIndex = typeindex;
}
void TeamClass::Took_Damage(FootClass * obj, ResultType result, TechnoClass * source)
{
	Record.TeamTookDamage_Calls++;
	Record.TeamTookDamage_LastObjNonNull = obj != 0;
	Record.TeamTookDamage_LastResult = (int)result;
	Record.TeamTookDamage_LastSourceNonNull = source != 0;
}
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
short const * ObjectClass::Overlap_List(void) const
{
	Record.OverlapList_Calls++;
	static short const dummy[1] = { 0 };
	return dummy;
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

TechnoClass::TechnoClass(void)
{
	memset(this, 0, sizeof(*this));
	House = 0;
	ArchiveTarget = TARGET_NONE;
}
TechnoClass::TechnoClass(HousesType house)
{
	memset(this, 0, sizeof(*this));
	House = HouseClass::As_Pointer(house);
	ArchiveTarget = TARGET_NONE;
}
extern "C" void CNC_DriveTd_Set_PlayerPtr(void *ptr) { PlayerPtr = (HouseClass *)ptr; }

/* Plain TechnoClass reaches (shipped bodies live in techno.cpp; the
** foot harness only needs deterministic plain answers, mirrored in
** `lib.rs`). */
bool TechnoClass::Can_Player_Fire(void) const { return(false); }
bool TechnoClass::Can_Player_Move(void) const { return(false); }
void TechnoClass::Enter_Idle_Mode(bool initial) { (void)initial; }
void TechnoClass::Assign_Target(TARGET target) { TarCom = target; }
void TechnoClass::Player_Assign_Mission(MissionType order, TARGET target, TARGET destination) { (void)order; (void)target; (void)destination; }
bool TechnoClass::Target_Something_Nearby(ThreatType threat) { (void)threat; return(false); }
void TechnoClass::Scatter(COORDINATE source, bool forced, bool nokidding) { (void)source; (void)forced; (void)nokidding; }
int TechnoClass::Risk(void) const { return(0); }
void TechnoClass::Random_Animate(void) {}
bool TechnoClass::In_Range(COORDINATE coord, int which) const { (void)coord; (void)which; return(false); }
bool TechnoClass::In_Range(TARGET target, int which, bool reciprocal_check) const { (void)target; (void)which; (void)reciprocal_check; return(false); }
bool TechnoClass::In_Range(ObjectClass const * target, int which, bool reciprocal_check) const { (void)target; (void)which; (void)reciprocal_check; return(false); }
TARGET TechnoClass::Greatest_Threat(ThreatType threat) const { (void)threat; return(TARGET_NONE); }
int TechnoClass::Refund_Amount(void) const { return(0); }
void TechnoClass::Stun(void) {}
bool TechnoClass::Revealed(HouseClass * house) { (void)house; return(false); }
bool TechnoClass::Mark(MarkType mark) { (void)mark; return(false); }
void TechnoClass::Per_Cell_Process(bool center) { (void)center; }
void TechnoClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { (void)tarcom; (void)navcom; Mission = mission; SuspendedMission = mission; }
bool TechnoClass::Restore_Mission(void) { return(false); }
RadioMessageType TechnoClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param) { (void)from; (void)message; (void)param; return(RADIO_STATIC); }
void TechnoClass::Debug_Dump(MonoClass *mono) const { (void)mono; }
bool TechnoClass::Unlimbo(COORDINATE coord, DirType dir) { (void)dir; Coord = coord; IsInLimbo = 0; return(true); }
int TechnoClass::Weapon_Range(int which) const { (void)which; return(0); }
bool TechnoClass::Is_Discovered_By_Player(HouseClass *player) const { (void)player; return(false); }
bool TechnoClass::Is_Owned_By_Player(HouseClass *player) const { (void)player; return(false); }
ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source) { (void)damage; (void)distance; (void)warhead; (void)source; return(RESULT_NONE); }
void TechnoClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
PathType * FootClass::Find_Path(CELL dest, FacingType *final_moves, int maxlen, MoveType threshhold) { (void)dest; (void)final_moves; (void)maxlen; (void)threshhold; return(0); }

HousesType TechnoClass::Owner(void) const { return(HOUSE_NONE); }
void TechnoClass::Do_Shimmer(void) {}
short const * TechnoClass::Occupy_List(bool standing) const { (void)standing; static short const dummy[1] = { 0 }; return(dummy); }
void FootClass::Code_Pointers(void) {}
void FootClass::Decode_Pointers(void) {}
TechnoTypeClass::TechnoTypeClass(
		int name_, char const *ininame_, unsigned char level_, long pre_,
		bool is_leader_, bool is_scanner_, bool is_nominal_, bool is_transporter_,
		bool is_flammable_, bool is_crushable_, bool is_stealthy_, bool is_selectable_,
		bool is_legal_target_, bool is_insignificant_, bool is_immune_, bool is_theater_,
		bool is_twoshooter_, bool is_turret_equipped_, bool is_repairable_, bool is_buildable_,
		bool is_crew_, int ammo_, unsigned short strength_, MPHType maxspeed_,
		int sightrange_, int cost_, int scenario_, int risk_, int reward_, int ownable_,
		WeaponType primary_, WeaponType secondary_, ArmorType armor_)
	: ObjectTypeClass(true, is_flammable_, is_crushable_, is_stealthy_, is_selectable_, is_legal_target_, is_insignificant_, is_immune_, name_, ininame_, armor_, strength_), IsLeader(is_leader_ ? 1 : 0), IsScanner(is_scanner_ ? 1 : 0),
	  IsNominal(is_nominal_ ? 1 : 0), IsTheater(is_theater_ ? 1 : 0),
	  IsTurretEquipped(is_turret_equipped_ ? 1 : 0), IsTwoShooter(is_twoshooter_ ? 1 : 0),
	  IsRepairable(is_repairable_ ? 1 : 0), IsBuildable(is_buildable_ ? 1 : 0),
	  IsCrew(is_crew_ ? 1 : 0), IsTransporter(is_transporter_ ? 1 : 0),
	  SightRange(sightrange_), Cost(cost_), Scenario((unsigned char)scenario_),
	  Level(level_), Pre(pre_), Risk(risk_), Reward(reward_), MaxSpeed(maxspeed_),
	  MaxAmmo(ammo_), Ownable((unsigned short)ownable_), CameoData(0),
	  Primary(primary_), Secondary(secondary_)
{
	(void)ininame_; (void)is_flammable_; (void)is_crushable_; (void)is_stealthy_;
	(void)is_selectable_; (void)is_legal_target_; (void)is_insignificant_; (void)is_immune_;
	(void)strength_; (void)armor_;
}


    /* ---- drive_td recorders ------------------------------------------------- */
    unsigned Scenario = 0;
    GroundType const Ground[LAND_COUNT] = {};

    ObjectClass * CellClass::Cell_Object(int x, int y) const
    {
    	(void)x; (void)y;
    	Record.CellObject_Calls++;
    	return OccupierPtr;
    }
    void CellClass::Shimmer(void)
    {
    	Record.Shimmer_Calls++;
    }
    void CellClass::Incoming(COORDINATE threat, bool forced, bool nokidding)
    {
    	(void)nokidding;
    	Record.Incoming_Calls++;
    	Record.Incoming_LastThreat = (unsigned)threat;
    	Record.Incoming_LastForced = forced ? 1 : 0;
    }
    void ObjectClass::Record_The_Kill(TechnoClass * source)
    {
    	Record.RecordKill_Calls++;
    	Record.RecordKill_LastObjNonNull = source != 0;
    }
    bool ObjectClass::Limbo(void)
    {
    	Record.ObjLimbo_Calls++;
    	IsInLimbo = 1;
    	return true;
    }
    OverlayClass::OverlayClass(OverlayType type, CELL pos, HousesType house)
    {
    	(void)house;
    	Record.OverlayCreate_Calls++;
    	Record.OverlayCreate_LastType = (int)type;
    	Record.OverlayCreate_LastCell = (int)pos;
    	RTTI = RTTI_OVERLAY;
    }
    extern "C" void CNC_DriveTd_Set_Scenario(unsigned v) { Scenario = v; }
    /* FootClass foreign reaches: shipped FOOT.CPP bodies for the simple
    ** drivers (mirrored in lib.rs), recorders for the rest. */
    FootClass::FootClass(void) : Speed(0)
    {
    	IsDriving = false;
    	IsInitiated = false;
    	IsPlanningToLook = false;
    	IsDeploying = false;
    	IsNewNavCom = false;
    	IsFiring = false;
    	IsRotating = false;
    	IsUnloading = false;
    	NavCom = TARGET_NONE;
    	SuspendedNavCom = TARGET_NONE;
    	Path[0] = FACING_NONE;
    	HeadToCoord = NULL;
    	Member = 0;
    	Team = 0;
    	PathDelay = 0;
    	TryTryAgain = PATH_RETRY;
    	if (House) {
    		House->CurUnits++;
    	}
    	Group = -1;
    }
    FootClass::~FootClass(void)
    {
    	if (GameActive && House) {
    		House->CurUnits--;
    	}
    }
    FootClass::FootClass(HousesType house) : TechnoClass(house), Speed(0)
    {
    	Member = 0;
    	Team = 0;
    	Path[0] = FACING_NONE;
    	NavCom = TARGET_NONE;
    	SuspendedNavCom = TARGET_NONE;
    	IsUnloading = false;
    	IsDriving = false;
    	IsInitiated = false;
    	IsRotating = false;
    	IsFiring = false;
    	IsDeploying = false;
    	IsNewNavCom = false;
    	IsPlanningToLook = false;
    	HeadToCoord = 0L;
    	PathDelay = 0;
    	Group = -1;
    	TryTryAgain = PATH_RETRY;
    	House->CurUnits++;
    }
    void FootClass::Set_Speed(int speed)
    {
    	speed &= 0xFF;
    	((unsigned char &)Speed) = speed;
    }
    bool FootClass::Stop_Driver(void)
    {
    	if (HeadToCoord) {
    		HeadToCoord = NULL;
    		Set_Speed(0);
    		IsDriving = false;
    		return(true);
    	}
    	return(false);
    }
    bool FootClass::Start_Driver(COORDINATE &headto)
    {
    	Stop_Driver();
    	if (headto) {
    		HeadToCoord = headto;
    		IsDriving = true;
    		if (Map[Coord_Cell(headto)].Goodie_Check(this)) {
    			return(true);
    		}
    		HeadToCoord = NULL;
    		IsDriving = false;
    	}
    	return(false);
    }
    void FootClass::Assign_Destination(TARGET target)
    {
    	NavCom = target;
    }
    bool FootClass::Mark(MarkType mark)
    {
    	if (TechnoClass::Mark(mark)) {
    		return(true);
    	}
    	return(false);
    }
    void FootClass::Approach_Target(void)
    {
    	Record.FootApproach_Calls++;
    }
    void FootClass::Per_Cell_Process(bool center)
    {
    	TriggerClass * trigger = Map[Coord_Cell(Coord)].Get_Trigger();
    	if (Cloak != CLOAKED && trigger && trigger->House == Owner()) {
    		trigger->Spring(EVENT_PLAYER_ENTERED, Coord_Cell(Coord));
    	}
    	Map[Coord_Cell(Coord)].Goodie_Check(this, true);
    	TechnoClass::Per_Cell_Process(center);
    }
    void TechnoClass::Do_Uncloak(void) {}
void TechnoClass::AI(void) {}
bool FootClass::Basic_Path(void) { return(false); }
int FootClass::Optimize_Moves(PathType *path, MoveType threshhold) { (void)path; (void)threshhold; return(0); }
int FootClass::Mission_Move(void) { return(0); }
int FootClass::Mission_Capture(void) { return(0); }
int FootClass::Mission_Attack(void) { return(0); }
int FootClass::Mission_Guard(void) { return(0); }
int FootClass::Mission_Hunt(void) { return(0); }
int FootClass::Mission_Timed_Hunt(void) { return(0); }
int FootClass::Mission_Enter(void) { return(0); }
int FootClass::Mission_Guard_Area(void) { return(0); }
MoveType FootClass::Can_Enter_Cell(CELL, FacingType) const { return(MOVE_OK); }
void FootClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom) { SuspendedNavCom = NavCom; TechnoClass::Override_Mission(mission, tarcom, navcom); Assign_Destination(navcom); }
bool FootClass::Restore_Mission(void) { return(false); }
RadioMessageType FootClass::Receive_Message(RadioClass * from, RadioMessageType message, long & param) { (void)from; (void)message; (void)param; return(RADIO_STATIC); }
bool FootClass::Can_Demolish(void) const { return(false); }
COORDINATE FootClass::Sort_Y(void) const { if (IsUnloading) { return(Coord_Add(Coord, 0x01000000L)); } return(Coord_Add(Coord, 0x00300000L)); }
COORDINATE FootClass::Likely_Coord(void) const { if (Head_To_Coord()) { return(Head_To_Coord()); } return(Target_Coord()); }
bool FootClass::Unlimbo(COORDINATE coord, DirType dir) { if (TechnoClass::Unlimbo(coord, dir)) { Path[0] = FACING_NONE; return(true); } return(false); }
bool FootClass::Limbo(void) { if (!IsInLimbo && Team) { Team->Remove(this); } return(TechnoClass::Limbo()); }
void FootClass::Active_Click_With(ActionType action, ObjectClass * object) { (void)action; (void)object; }
void FootClass::Active_Click_With(ActionType action, CELL cell) { (void)action; (void)cell; }
void FootClass::Stun(void) { Assign_Destination(TARGET_NONE); Path[0] = FACING_NONE; Stop_Driver(); }
ResultType FootClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source) { (void)damage; (void)distance; (void)warhead; (void)source; return(RESULT_NONE); }
void FootClass::Death_Announcement(TechnoClass const * source) const { (void)source; }
void FootClass::Sell_Back(int control) { (void)control; }
TARGET FootClass::Greatest_Threat(ThreatType method) const { (void)method; return(TARGET_NONE); }
void FootClass::Detach(TARGET target, bool all) { (void)target; (void)all; }
void FootClass::Detach_All(bool all) { (void)all; }
void FootClass::Assign_Mission(MissionType order) { Path[0] = FACING_NONE; TechnoClass::Assign_Mission(order); }
int FootClass::Offload_Tiberium_Bail(void) { return(0); }
void DriveClass::Code_Pointers(void) {}
void DriveClass::Decode_Pointers(void) {}
void FootClass::Debug_Dump(MonoClass *mono) const { (void)mono; }

    