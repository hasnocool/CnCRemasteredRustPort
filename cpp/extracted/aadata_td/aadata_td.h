#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// TIBERIANDAWN/AADATA.CPP declarations: TYPE.H AbstractTypeClass (:232),
// ObjectTypeClass (:272), TechnoTypeClass (:395), AircraftTypeClass (:1724),
// de-virtualised, with shipped constructor bodies.
#ifndef AADATA_TD_H
#define AADATA_TD_H
#include "aadatatdstub.h"
class AbstractTypeClass {
	public:
		char IniName[9];
		int Name;
		AbstractTypeClass(void) {}
		AbstractTypeClass(int name, char const * ini) {
			Name = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		}
		AbstractTypeClass(NoInitClass const &) {}
};
class ObjectTypeClass : public AbstractTypeClass {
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
		ObjectTypeClass(NoInitClass const & x) : AbstractTypeClass(x) {}
		ObjectTypeClass(bool is_sentient, bool is_flammable, bool is_crushable,
			bool is_stealthy, bool is_selectable, bool is_legal_target,
			bool is_insignificant, bool is_immune, int name, char const *ini,
			ArmorType armor, unsigned short strength) : AbstractTypeClass(name, ini) {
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
		void const * Get_Image_Data(void) const {return ImageData;}
		void const * Get_Radar_Data(void) const {return RadarIcon;}
		void const * Get_Cameo_Data(void) const {return 0;}
};
class TechnoTypeClass : public ObjectTypeClass {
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
		TechnoTypeClass(NoInitClass const & x) : ObjectTypeClass(x) {}
		TechnoTypeClass(int name, char const *ininame, unsigned char level, cnc_long pre,
			bool is_leader, bool is_scanner, bool is_nominal, bool is_transporter,
			bool is_flammable, bool is_crushable, bool is_stealthy, bool is_selectable,
			bool is_legal_target, bool is_insignificant, bool is_immune, bool is_theater,
			bool is_twoshooter, bool is_turret_equipped, bool is_repairable,
			bool is_buildable, bool is_crew, int ammo, unsigned short strength,
			MPHType maxspeed, int sightrange, int cost, int scenario, int risk,
			int reward, int ownable, WeaponType primary, WeaponType secondary,
			ArmorType armor) :
			ObjectTypeClass(true, is_flammable, is_crushable, is_stealthy, is_selectable,
				is_legal_target, is_insignificant, is_immune, name, ininame, armor, strength) {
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
			risk = risk;
			Risk = 0;
			if (primary != WEAPON_NONE) {
				Risk = (Weapons[primary].Attack * (Weapons[primary].Range >> 4)) / Weapons[primary].ROF;
			}
		}
		int Max_Passengers(void) const { if (IsTransporter) return(5); return(0); }
};
class AircraftTypeClass : public TechnoTypeClass {
	enum UnitTypeClassRepairEnums { REPAIR_PERCENT=102, REPAIR_STEP=2 };
	public:
		unsigned IsFixedWing:1;
		unsigned IsLandable:1;
		unsigned IsRotorEquipped:1;
		unsigned IsRotorCustom:1;
		AircraftType Type;
		unsigned char ROT;
		MissionType Mission;
		AircraftTypeClass(NoInitClass const & x) : TechnoTypeClass(x) {}
		AircraftTypeClass(AircraftType airtype, int name, char const *ininame,
			unsigned char level, cnc_long pre, bool is_leader, bool is_twoshooter,
			bool is_transporter, bool is_fixedwing, bool is_rotorequipped,
			bool is_rotorcustom, bool is_landable, bool is_crushable,
			bool is_stealthy, bool is_selectable, bool is_legal_target,
			bool is_insignificant, bool is_immune, bool is_theater,
			bool is_repairable, bool is_buildable, bool is_crew, int ammo,
			unsigned short strength, int sightrange, int cost, int scenario,
			int risk, int reward, int ownable, WeaponType primary,
			WeaponType secondary, ArmorType armor, MPHType MaxSpeed, int ROT,
			MissionType deforder);
		RTTIType What_Am_I(void) const;
		static AircraftType From_Name(char const *name);
		static AircraftTypeClass const & As_Reference(AircraftType a) {return *Pointers[a];}
		static void Init(TheaterType);
		static void One_Time(void);
		static void Prep_For_Add(void);
		int Repair_Cost(void) const;
		int Repair_Step(void) const;
		void Dimensions(int &width, int &height) const;
		bool Create_And_Place(CELL, HousesType) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;
		BuildingClass * Who_Can_Build_Me(bool intheory, bool legal, HousesType house) const;
		int Max_Pips(void) const;
		static void const * LRotorData;
		static void const * RRotorData;
	private:
		static AircraftTypeClass const * const Pointers[AIRCRAFT_COUNT];
};
#endif
