#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// TIBERIANDAWN/UDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass`,
// `TYPE.H:395-620`'s `TechnoTypeClass` and `TYPE.H:858-1070`'s
// `UnitTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef UDATA_TD_H
#define UDATA_TD_H

#include "udatastub.h"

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
		int32_t Pre;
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
		int Max_Passengers(void) const;
};

/* `TECHNO.CPP:149-230`: the shipped constructor body, verbatim. */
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
	Ownable = ownable;
	Reward = reward;
	Scenario = scenario;
	SightRange = sightrange;

	/*
	** Units risk value is based on the type of weapon he has and the
	** rate of fire it shoots at.
	*/
	risk = risk;
	Risk = 0;
	if (primary != WEAPON_NONE) {
		Risk = (Weapons[primary].Attack * (Weapons[primary].Range >> 4)) / Weapons[primary].ROF;
	}
}

/* `TECHNO.CPP:3066-3073`: the shipped body. */
inline int TechnoTypeClass::Max_Passengers(void) const
{
	if (IsTransporter) {
		return(5);
	}
	return(0);
}

/* `TYPE.H:858-1070`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class UnitTypeClass : public TechnoTypeClass
{
	public:
		enum UnitTypeClassRepairEnums {
			TIBERIUM_STEP=25,
			STEP_COUNT=28,
			FULL_LOAD_CREDITS=(TIBERIUM_STEP*STEP_COUNT),
			REPAIR_PERCENT=102,
			REPAIR_STEP=4
		};

		unsigned IsCrateGoodie:1;
		unsigned IsPieceOfEight:1;
		unsigned IsCrusher:1;
		unsigned IsToHarvest:1;
		unsigned IsChunkyShape:1;
		unsigned IsRadarEquipped:1;
		unsigned IsFireAnim:1;
		unsigned IsLockTurret:1;
		unsigned IsTracked:1;
		unsigned IsGigundo:1;
		unsigned IsCloakable:1;
		unsigned IsAnimating:1;

		UnitType Type;
		SpeedType Speed;
		unsigned char ROT;
		signed char TurretOffset;
		MissionType Mission;
		AnimType Explosion;
		int MaxSize;

		UnitTypeClass	(
						UnitType type,
						int name,
						char const *ininame,
						AnimType exp,
						unsigned char level,
						cnc_long pre,
						bool is_goodie,
						bool is_leader,
						bool is_eight,
						bool is_nominal,
						bool is_transporter,
						bool is_crushable,
						bool is_crusher,
						bool is_harvest,
						bool is_stealthy,
						bool is_selectable,
						bool is_legal_target,
						bool is_insignificant,
						bool is_immune,
						bool is_turret_equipped,
						bool is_twoshooter,
						bool is_repairable,
						bool is_buildable,
						bool is_crew,
						bool is_radar_equipped,
						bool is_fire_anim,
						bool is_lock_turret,
						bool is_tracked,
						bool is_gigundo,
						bool is_chunky,
						bool is_cloakable,
						bool is_animating,
						int ammo,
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
						SpeedType speed,
						MPHType maxSpeed,
						unsigned rot,
						int toffset,
						MissionType order);

		static UnitType From_Name(char const *name);
		static UnitTypeClass const & As_Reference(UnitType type);
		static void Init(TheaterType theater);
		static void One_Time(void);
		static void Prep_For_Add(void);

		void Dimensions(int &width, int &height) const;
		bool Create_And_Place(CELL cell, HousesType house) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		short const * Occupy_List(bool placement=false) const;
		BuildingClass * Who_Can_Build_Me(bool intheory, bool legal, HousesType house) const;
		int Max_Pips(void) const;
		int Repair_Cost(void) const;
		int Repair_Step(void) const;

		static void const * WakeShapes;

	private:
		static UnitTypeClass const * const Pointers[UNIT_COUNT];
};

#endif
