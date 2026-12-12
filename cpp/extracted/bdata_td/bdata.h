#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// TIBERIANDAWN/BDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass`,
// `TYPE.H:395-620`'s `TechnoTypeClass` and `TYPE.H:587-856`'s
// `BuildingTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef BDATA_TD_H
#define BDATA_TD_H

#include "bdatastub.h"

/* `TYPE.H:232-270`, with the shipped constructor body from
** `ABSTRACT.CPP:96-101`. */
class AbstractTypeClass
{
	public:
		char IniName[9];
		int Name;

		AbstractTypeClass(int name, char const * ini)
		{
			Name = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name_String(void) const {return(IniName);}
};

/* `TYPE.H:272-365`, with the shipped constructor body from
** `OBJECT.CPP:113-139`. */
class ObjectTypeClass : public AbstractTypeClass
{
	public:
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsFlammable:1;
		unsigned IsSentient:1;

		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		void const * RadarIcon;

		ObjectTypeClass(bool is_sentient,
							bool is_flammable,
							bool is_crushable,
							bool is_stealthy,
							bool is_selectable,
							bool is_legal_target,
							bool is_insignificant,
							bool is_immune,
							int fullname,
							char const *name,
							ArmorType armor,
							unsigned short strength) :
			AbstractTypeClass(fullname, name)
		{
			IsSentient = is_sentient;
			IsFlammable = is_flammable;
			IsCrushable = is_crushable;
			IsStealthy = is_stealthy;
			IsSelectable = is_selectable;
			IsLegalTarget = is_legal_target;
			IsInsignificant = is_insignificant;
			IsImmune = is_immune;
			Armor = armor;
			MaxStrength = strength;
			ImageData = NULL;
		};

		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `TYPE.H:395-620`, byte for byte apart from the dropped virtuals. */
class TechnoTypeClass : public ObjectTypeClass
{
	public:
		unsigned IsLeader:1;
		unsigned IsScanner:1;
		unsigned IsNominal:1;
		unsigned IsTheater:1;
		unsigned IsTurretEquipped:1;
		unsigned IsTwoShooter:1;
		unsigned IsRepairable:1;
		unsigned IsBuildable:1;
		unsigned IsCrew:1;
		unsigned IsTransporter:1;

		int SightRange;
		int Cost;
		unsigned char Scenario;
		unsigned char Level;
		cnc_long Pre;
		int Risk, Reward;
		MPHType MaxSpeed;
		int MaxAmmo;
		unsigned short Ownable;
		void const * CameoData;
		WeaponType Primary;
		WeaponType Secondary;

		TechnoTypeClass(
				int name,
				char const *ininame,
				unsigned char level,
				cnc_long pre,
				bool is_leader,
				bool is_scanner,
				bool is_nominal,
				bool is_transporter,
				bool is_flammable,
				bool is_crushable,
				bool is_stealthy,
				bool is_selectable,
				bool is_legal_target,
				bool is_insignificant,
				bool is_immune,
				bool is_theater,
				bool is_twoshooter,
				bool is_turret_equipped,
				bool is_repairable,
				bool is_buildable,
				bool is_crew,
				int ammo,
				unsigned short strength,
				MPHType maxspeed,
				int sightrange,
				int cost,
				int scenario,
				int risk,
				int reward,
				int ownable,
				WeaponType primary,
				WeaponType secondary,
				ArmorType armor);

		void const * Get_Cameo_Data(void) const {return CameoData;}
		int Full_Name(void) const {return(Name);}
		int Raw_Cost(void) const {return(Cost);}
		int Cost_Of(void) const {return(Cost);}
};

/* `TECHNO.CPP:149-230`: the shipped constructor body, with the `Weapons`
** risk arithmetic reduced to `Risk = 0` (declared reduction). */
inline TechnoTypeClass::TechnoTypeClass(
		int name,
		char const *ininame,
		unsigned char level,
		cnc_long pre,
		bool is_leader,
		bool is_scanner,
		bool is_nominal,
		bool is_transporter,
		bool is_flammable,
		bool is_crushable,
		bool is_stealthy,
		bool is_selectable,
		bool is_legal_target,
		bool is_insignificant,
		bool is_immune,
		bool is_theater,
		bool is_twoshooter,
		bool is_turret_equipped,
		bool is_repairable,
		bool is_buildable,
		bool is_crew,
		int ammo,
		unsigned short strength,
		MPHType maxspeed,
		int sightrange,
		int cost,
		int scenario,
		int risk,
		int reward,
		int ownable,
		WeaponType primary,
		WeaponType secondary,
		ArmorType armor) :
	ObjectTypeClass(true,
						is_flammable,
						is_crushable,
						is_stealthy,
						is_selectable,
						is_legal_target,
						is_insignificant,
						is_immune,
						name,
						ininame,
						armor,
						strength)
{
	Level = level;
	Pre = pre;
	MaxAmmo = ammo;
	MaxSpeed = maxspeed;
	CameoData = NULL;
	Primary = primary,
	Secondary = secondary,
	Cost = cost;
	IsLeader = is_leader;
	IsScanner = is_scanner;
	IsTransporter = is_transporter;
	IsTwoShooter = is_twoshooter;
	IsBuildable = is_buildable;
	IsCrew = is_crew;
	IsTheater = is_theater;
	IsRepairable = is_repairable;
	IsTurretEquipped = is_turret_equipped;
	IsNominal = is_nominal;
	Ownable = (unsigned short)ownable;
	Reward = reward;
	Scenario = (unsigned char)scenario;
	SightRange = sightrange;
	Risk = 0;
	(void)risk;
}

/* `TYPE.H:587-856`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class BuildingTypeClass : public TechnoTypeClass {
		enum BuildingTypeClassRepairEnums {
			REPAIR_PERCENT=102,
			REPAIR_STEP=5
		};

	public:
		unsigned IsBibbed:1;
		unsigned IsWall:1;
		unsigned IsFactory:1;
		unsigned IsSimpleDamage:1;
		unsigned IsSturdy:1;
		unsigned IsCaptureable:1;
		unsigned IsRegulated:1;
		unsigned IsUnsellable:1;

		RTTIType ToBuild;
		COORDINATE ExitPoint;
		short const *ExitList;
		StructType Type;
		cnc_ulong CanEnter;
		DirType StartFace;
		unsigned Capacity;
		int Power;
		int Drain;
		BSizeType Size;

		typedef struct {
			int	Start;
			int	Count;
			int	Rate;
		} AnimControlType;
		AnimControlType Anims[BSTATE_COUNT];

		BuildingTypeClass(
						StructType type,
						int name,
						char const *ininame,
						COORDINATE exitpoint,
						unsigned char level,
						cnc_long pre,
						bool is_scanner,
						bool is_regulated,
						bool is_bibbed,
						bool is_nominal,
						bool is_wall,
						bool is_factory,
						bool is_capturable,
						bool is_flammable,
						bool is_simpledamage,
						bool is_stealthy,
						bool is_selectable,
						bool is_legal_target,
						bool is_insignificant,
						bool is_immune,
						bool is_theater,
						bool is_turret_equipped,
						bool is_twoshooter,
						bool is_repairable,
						bool is_buildable,
						bool is_crew,
						bool is_sturdy,
						RTTIType tobuild,
						DirType sframe,
						unsigned short strength,
						int sightrange,
						int cost,
						int scenario,
						int risk,
						int reward,
						int ownable,
						WeaponType primary,
						WeaponType secondary,
						ArmorType armor,
						cnc_ulong canenter,
						unsigned capacity,
						int power,
						int drain,
						BSizeType size,
						short const *exitlist,
						short const *sizelist,
						short const *overlap,
						bool is_unsellable=false);

		operator StructType(void) const {return(Type);};

		static BuildingTypeClass const &  As_Reference(StructType type);
		static StructType  From_Name(char const *name);
		static void  Init(TheaterType theater);
		static void One_Time(void);
		static void Prep_For_Add(void);

		int  Width(void) const;
		int  Height(void) const;

		int  Cost_Of(void) const;
		int  Full_Name(void) const;
		COORDINATE  Coord_Fixup(COORDINATE coord) const {return coord & 0xFF00FF00L;}
		int  Max_Pips(void) const;
		void  Dimensions(int &width, int &height) const;
		int  Legal_Placement(CELL pos) const;
		bool  Create_And_Place(CELL cell, HousesType house) const;
		ObjectClass *  Create_One_Of(HouseClass * house) const;
		short const *  Occupy_List(bool placement=false) const;
		short const *  Overlap_List(void) const;
		BuildingClass *  Who_Can_Build_Me(bool intheory, bool legal, HousesType house) const;
		void const *  Get_Buildup_Data(void) const {return(BuildupData);};

		int  Raw_Cost(void) const;
		int  Repair_Cost(void) const;
		int  Repair_Step(void) const;
		bool  Bib_And_Offset(SmudgeType & bib, CELL & cell) const;

	private:
		short const *OccupyList;
		short const *OverlapList;

		static BuildingTypeClass const * const Pointers[STRUCT_COUNT];

		void const * BuildupData;

		void  Init_Anim(BStateType state, int start, int count, int rate) const;
};

#endif
