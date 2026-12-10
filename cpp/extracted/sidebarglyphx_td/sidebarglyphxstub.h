// The closure `sidebarglyphx.cpp` needs from the object model -- Red Alert copy.
//
// `REDALERT/SIDEBARGlyphx.CPP` includes `function.h`, the umbrella that pulls
// in the whole object model. Measured with `tools/measure_units.py --defines
// shipped`: the unit is 308 own live lines; the `*Class` names its live lines
// reach are EventClass, FactoryClass, HouseClass, SidebarGlyphxClass (the
// module), StripClass, TechnoClass and TechnoTypeClass.
//
// The bases are supplied here with shipped bodies where the unit reaches them:
// `StageClass` is `STAGE.H:59-79` verbatim (Stage/Timer/Rate, Graphic_Logic);
// `ControlClass` is narrowed to the fields the header's nested `SelectClass`
// carries. The factory/house/techno/event surface is recorded by
// `sidebarglyphxstub.cpp`, translated with the unit, so both halves of the
// differential harness run the same closure.
//
// Pinned shipped values: RTTIType (`DEFINES.H:422-455`: NONE 0, AIRCRAFT 1,
// BUILDING 5, BUILDINGTYPE 6, INFANTRY 13, INFANTRYTYPE 14, SPECIAL 19,
// UNIT 28, VESSEL 30, COUNT 32); SpecialWeaponType (`DEFINES.H:806-818`:
// NONE -1, SONAR_PULSE 0, COUNT 8, FIRST 0, ANY 1); HousesType HOUSE_NONE -1
// (`DEFINES.H:1172`); VoxType (`DEFINES.H:3349-3405`: NONE -1, NO_FACTORY 2,
// CONSTRUCTION 3, UNIT_READY 4, NEW_CONSTRUCT 5, CANCELED 12, BUILDING 13,
// SELECT_TARGET 23, SUSPENDED 26, TRAINING 52); KN_BUTTON 0x8000
// (`KEY.H:63,649`). EventClass enumerators are narrowed (EVENT.H:63-70 order
// PLACE/PRODUCE/SUSPEND/ABANDON/SPECIAL_PLACE kept, values rebased).
#ifndef SIDEBARGLYPHXSTUB_H
#define SIDEBARGLYPHXSTUB_H

#include <string.h>
#include <new>

#ifndef WIN32
#define WIN32 1
#endif
#ifndef ENGLISH
#define ENGLISH 1
#endif
#define RESFACTOR 2
#define SIDEBAR_WID 80
#define ICON_PIXEL_W 24
#define REFRESH_SIDEBAR 32766
#define _MAX_FNAME 256
#define _MAX_EXT 256

typedef enum RTTIType {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL, RTTI_COUNT
} RTTIType;

typedef enum SpecialWeaponType {
	SPC_NONE=0, SPC_ION_CANNON, SPC_NUCLEAR_BOMB, SPC_AIR_STRIKE, SPC_COUNT,
	SPC_FIRST=0, SPC_ANY=1
} SpecialWeaponType;

typedef enum HousesType {
	HOUSE_NONE=-1, HOUSE_GOOD=0, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;

typedef enum TheaterType {
	THEATER_NONE=-1, THEATER_TEMPERATE=0, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST=0
} TheaterType;

typedef enum KeyNumType {
	KN_NONE=0, KN_TAB=9, KN_UP=0x100, KN_DOWN=0x101, KN_BUTTON=0x8000
} KeyNumType;

typedef enum VoxType {
	VOX_NONE=-1, VOX_ACCOMPLISHED=0, VOX_FAIL, VOX_NO_FACTORY, VOX_CONSTRUCTION,
	VOX_UNIT_READY, VOX_NEW_CONSTRUCT, VOX_DEPLOY, VOX_STRUCTURE_DESTROYED,
	VOX_INSUFFICIENT_POWER, VOX_NO_CASH, VOX_CONTROL_EXIT, VOX_REINFORCEMENTS,
	VOX_CANCELED, VOX_BUILDING, VOX_LOW_POWER, VOX_NEED_MO_MONEY,
	VOX_BASE_UNDER_ATTACK, VOX_UNABLE_TO_BUILD, VOX_PRIMARY_SELECTED,
	VOX_MADTANK_DEPLOYED, VOX_none3, VOX_none4, VOX_UNIT_LOST, VOX_SELECT_TARGET,
	VOX_PREPARE, VOX_NEED_MO_CAPACITY, VOX_SUSPENDED, VOX_REPAIRING, VOX_none5,
	VOX_none6, VOX_AIRCRAFT_LOST, VOX_none7, VOX_ALLIED_FORCES_APPROACHING,
	VOX_ALLIED_APPROACHING, VOX_none8, VOX_none9, VOX_BUILDING_INFILTRATED,
	VOX_CHRONO_CHARGING, VOX_none10, VOX_none11, VOX_none12, VOX_none13,
	VOX_none14, VOX_none15, VOX_none16, VOX_none17, VOX_none18, VOX_none19,
	VOX_none20, VOX_TRAINING=52
} VoxType;

typedef int CELL;
typedef int COORDINATE;

extern bool Debug_Map;
extern bool ScenarioInit;

void Speak(VoxType vox);

class NoInitClass {
};

/* `STAGE.H:59-79`, body verbatim (Timer is a NoInitClass-carrying counter in
** the shipped header; narrowed to plain ints, every read is arithmetic). */
class StageClass {
	public:
		StageClass(void) : Stage(0), Timer(0), Rate(0) {}
		StageClass(NoInitClass const & x) : Timer(0), Rate(0) { (void)x; }

		int Fetch_Stage(void) const { return(Stage); }
		int Fetch_Rate(void) const { return(Rate); }
		void Set_Stage(int stage) { Stage = stage; }
		void Set_Rate(int rate) { Timer = rate; Rate = rate; }
		bool About_To_Change(void) const { return(Timer == 0 && Rate != 0); }
		bool Graphic_Logic(void) {
			if (About_To_Change()) {
				Stage++;
				Timer = Rate;
				return(true);
			}
			return(false);
		}

		int Stage;
		int Timer;
		int Rate;
};

struct RemapControlType {
	int Color;
};

class ControlClass {
	public:
		ControlClass(void) : ID(0), X(0), Y(0), Width(0), Height(0), Flags(0), IsToRepaint(0), IsSticky(0), IsDisabled(0) {}
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=0x0001|0x0004, int sticky=false)
			: ID(id), X(x), Y(y), Width(w), Height(h), Flags(flags), IsToRepaint(0), IsSticky(sticky ? 1 : 0), IsDisabled(0) {}
		ControlClass(NoInitClass const & x) : ID(0), X(0), Y(0), Width(0), Height(0), Flags(0), IsToRepaint(0), IsSticky(0), IsDisabled(0) { (void)x; }
		virtual int Action(unsigned flags, KeyNumType & key) { (void)flags; (void)key; return(1); }
		static RemapControlType * Get_Color_Scheme(void);

		unsigned ID;
		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
};

class FileClass {
};

bool Read_Object(void *ptr, int class_size, FileClass & file, bool has_vtable);
bool Write_Object(void *ptr, int class_size, FileClass & file);

class Straw {
	public:
		int Get(void * buf, int len);
};

class Pipe {
	public:
		void Put(void const * buf, int len);
};

class BuildingClass {
};

class TechnoClass {
	public:
		TechnoClass(void) : Type(RTTI_NONE) {}
		RTTIType What_Am_I(void) const { return(Type); }
		bool Is_Techno(void) const { return(true); }
		BuildingClass * Who_Can_Build_Me(bool a, bool b);

		RTTIType Type;
};

class FactoryClass {
	public:
		FactoryClass(void) : Changed(false), Blocked(false), Completed(false), Building(false), ObjectRTTI(-1), SpecialItem(false), AbandonCount(0) {}
		bool Has_Changed(void) const { return(Changed); }
		bool Is_Blocked(void) const { return(Blocked); }
		bool Has_Completed(void) const { return(Completed); }
		bool Is_Building(void) const { return(Building); }
		int Completion(void) const { return(Stage); }
		TechnoClass * Get_Object(void);
		bool Get_Special_Item(void) const { return(SpecialItem); }
		void Abandon(void);

		bool Changed;
		bool Blocked;
		bool Completed;
		bool Building;
		int ObjectRTTI;
		bool SpecialItem;
		int AbandonCount;
		int Stage;
		TechnoClass Obj;
};

class FactoryListClass {
	public:
		FactoryClass * Raw_Ptr(int id);
};

extern FactoryListClass Factories;

class ObjectTypeClass {
	public:
		ObjectTypeClass(void) : CameoData(0), Cost(100) {}
		void const * Get_Cameo_Data(void) const { return(CameoData); }
		char const * Full_Name(void) const { return("StubType"); }
		int Cost_Of(void) const { return(Cost); }

		void const * CameoData;
		int Cost;
		static void const * PipShapes;
};

class TechnoTypeClass : public ObjectTypeClass {
	public:
		TechnoTypeClass(void) : Remap(0) {}
		void * Who_Can_Build_Me(bool a, bool b, HousesType house) const;

		int Remap;
};

TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);

class SuperWeaponStubClass {
	public:
		SuperWeaponStubClass(void) : Present(false), Ready(false), Stage(0), ImpatientCount(0) {}
		bool Is_Present(void) const { return(Present); }
		bool Is_Ready(void) const { return(Ready); }
		int Anim_Stage(void) const { return(Stage); }
		void Impatient_Click(void) { ImpatientCount++; }

		bool Present;
		bool Ready;
		int Stage;
		int ImpatientCount;
};

struct HouseTypeStub {
	HousesType House;
};

class HouseClass {
	public:
		HouseClass(void) : Class(0), ActLike(0), BScan(false), CostBias(1) {}
		static HouseClass * As_Pointer(HousesType house);
		void * Remap_Table(bool a, int remap);
		FactoryClass * Fetch_Factory(RTTIType type);
		bool Is_Hack_Prevented(RTTIType type, int id);
		void Manual_Place(BuildingClass * builder, BuildingClass * pending);

		HouseTypeStub * Class;
		SuperWeaponStubClass SuperWeapon[SPC_COUNT];
		SuperWeaponStubClass IonCannon;
		SuperWeaponStubClass NukeStrike;
		SuperWeaponStubClass AirStrike;
		int ActLike;
		bool BScan;
		int CostBias;
};

class EventClass {
	public:
		enum EventEnum {
			PLACE=10, PRODUCE=11, SUSPEND=12, ABANDON=13, SPECIAL_PLACE=14
		};
		EventClass(void) : Type(0), ID(0), Param(0) {}
		EventClass(int type, int id, int param) : Type(type), ID(id), Param(param) {}

		int Type;
		int ID;
		int Param;
};

class EventListClass {
	public:
		EventListClass(void) : Count(0) {}
		void Add(EventClass const & ev);

		int Count;
		EventClass Last;
};

extern EventListClass OutList;

class SidebarGlyphxClass;

SidebarGlyphxClass * Get_Current_Context_Sidebar(HouseClass * player_ptr);

/* Recorder controls for the differential harness (stub.cpp definitions). */
void Stub_Set_Tech_Present(int present);
void Stub_Set_Tech_Can_Build(int can);
void Stub_Set_Tech_Remap(int remap);
void Stub_Set_Tech_Cost(int cost);
void Stub_Set_Tech_Cameo(void const * cameo);
void Stub_Set_Factory_Present(int present);
void Stub_Set_Hack_Prevented(int prevented);
void Stub_Set_Builder_Present(int present);
void Stub_Set_Context_Sidebar(SidebarGlyphxClass * sidebar);
void Stub_Reset_Recorders(void);
int Stub_Speak_Count(void);
int Stub_Speak_Last(void);
int Stub_Event_Count(void);
int Stub_Event_Last_Type(void);
int Stub_Event_Last_ID(void);
int Stub_Event_Last_Param(void);
int Stub_Manual_Place_Count(void);
int Stub_Pipe_Put_Count(void);
int Stub_Pipe_Last_Len(void);
int Stub_Straw_Get_Count(void);
int Stub_Straw_Last_Len(void);

#endif
