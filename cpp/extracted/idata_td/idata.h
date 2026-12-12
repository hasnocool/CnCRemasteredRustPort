#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// TIBERIANDAWN/IDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass`,
// `TYPE.H:395-620`'s `TechnoTypeClass` and `TYPE.H:1074-1160`'s
// `InfantryTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef IDATA_H
#define IDATA_H

#include "idatastub.h"

/* `TYPE.H:232-270`'s `AbstractTypeClass`, with the shipped constructor body
** from `ABSTRACT.CPP:97-103`. */
class AbstractTypeClass
{
	public:
		char IniName[9];
		int Name;

		AbstractTypeClass(int name, char const * ini) :
			Name(name)
		{
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		AbstractTypeClass(void) {};

		int Full_Name(void) const {return Name;}
};

/* `TYPE.H:272-365`'s `ObjectTypeClass`, with the shipped constructor body
** from `OBJECT.CPP:113-135`. */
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

		ObjectTypeClass(	bool is_sentient,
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
								unsigned short strength
								);

		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `OBJECT.CPP:113-135`: the shipped body writes. */
inline ObjectTypeClass::ObjectTypeClass(
						bool is_sentient,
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
}

/* `TYPE.H:395-620`'s `TechnoTypeClass`, byte for byte apart from the dropped
** virtuals and the static shape pointers this unit never reaches. */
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
		int Risk,Reward;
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

		int Full_Name(void) const {return Name;}
};

/* `TECHNO.CPP:149-230`: the shipped body, including the `Weapons`-derived
** `Risk` write. */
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
	ObjectTypeClass(	true,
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
	Primary = primary;
	Secondary = secondary;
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

	risk = risk;
	Risk = 0;
	if (primary != WEAPON_NONE) {
		Risk = (Weapons[primary].Attack * (Weapons[primary].Range >> 4)) / Weapons[primary].ROF;
	}
}

/* `TYPE.H:1074-1160`'s `InfantryTypeClass`, verbatim apart from the dropped
** virtuals and the `SCENARIO_EDITOR`-only `Display`. */
class InfantryTypeClass : public TechnoTypeClass
{
	private:
		static InfantryTypeClass const * const Pointers[INFANTRY_COUNT];

	public:
		unsigned IsFemale:1;
		unsigned IsCrawling:1;
		unsigned IsCapture:1;
		unsigned IsFraidyCat:1;
		unsigned IsCivilian:1;
		unsigned IsAvoidingTiberium:1;

		InfantryType Type;
		DoInfoStruct DoControls[DO_COUNT];
		char FireLaunch;
		char ProneLaunch;

		InfantryTypeClass(
						InfantryType type,
						int name,
						char const *ininame,
						unsigned char level,
						cnc_long pre,
						bool is_female,
						bool is_leader,
						bool is_crawling,
						bool is_civilian,
						bool is_nominal,
						bool is_fraidycat,
						bool is_capture,
						bool is_theater,
						int ammo,
						int *do_table,
						int firelaunch,
						int pronelaunch,
						unsigned short strength,
						int sightrange,
						int cost,
						int scenario,
						int risk,
						int reward,
						int ownable,
						WeaponType primary,
						WeaponType secondary,
						MPHType maxSpeed);

		static InfantryType From_Name(char const *name);
		static InfantryTypeClass const & As_Reference(InfantryType type) {return *Pointers[type];};
		static void Init(TheaterType theater);
		static void One_Time(void);
		static void Prep_For_Add(void);

		bool Create_And_Place(CELL cell, HousesType house) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		short const * Occupy_List(bool placement=false) const;
		BuildingClass * Who_Can_Build_Me(bool intheory, bool legal, HousesType house) const;
		int Full_Name(void) const;
};

#endif
