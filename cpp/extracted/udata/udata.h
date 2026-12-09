// REDALERT/UDATA.CPP's declarations: `TYPE.H:44-107`'s `AbstractTypeClass`,
// `TYPE.H:180-267`'s `ObjectTypeClass`, `TYPE.H:318-620`'s
// `TechnoTypeClass` and `TYPE.H:846-1010`'s `UnitTypeClass`, de-virtualised
// (the unit reaches no virtual dispatch: the rest are the module's own
// definitions).
#ifndef UDATA_H
#define UDATA_H

#include "udatastub.h"

/* `TYPE.H:44-107`'s `AbstractTypeClass`, with the shipped constructor body
** from `ABSTRACT.CPP:131-138`. */
class AbstractTypeClass
{
	public:
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;

		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini) :
			RTTI(rtti),
			ID(id),
			FullName(name)
		{
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name(void) const {return(IniName);}
};

class Rect;

/* `TYPE.H:180-267`'s `ObjectTypeClass`, with the shipped constructor body
** from `OBJECT.CPP:2173-2204`. */
class ObjectTypeClass : public AbstractTypeClass
{
	public:
		char GraphicName[_MAX_FNAME];

		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsSentient:1;
		unsigned IsFootprint:1;

		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		Rect * DimensionData;
		void const * RadarIcon;

		ObjectTypeClass(	RTTIType rtti,
								int id,
								bool is_sentient,
								bool is_stealthy,
								bool is_selectable,
								bool is_legal_target,
								bool is_insignificant,
								bool is_immune,
								bool is_footprint,
								int fullname,
								char const * name
								);

		char const * Graphic_Name(void) const {
			if (GraphicName[0] != '\0') return(GraphicName);
			return(Name());
		}
		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `OBJECT.CPP:2173-2204`: the shipped initialiser list and the
** `DimensionData = NULL` body write. */
inline ObjectTypeClass::ObjectTypeClass(
						RTTIType rtti,
						int id,
						bool is_sentient,
						bool is_stealthy,
						bool is_selectable,
						bool is_legal_target,
						bool is_insignificant,
						bool is_immune,
						bool is_footprint,
						int fullname,
						char const * name) :
	AbstractTypeClass(rtti, id, fullname, name),
	IsCrushable(false),
	IsStealthy(is_stealthy),
	IsSelectable(is_selectable),
	IsLegalTarget(is_legal_target),
	IsInsignificant(is_insignificant),
	IsImmune(is_immune),
	IsSentient(is_sentient),
	IsFootprint(is_footprint),
	Armor(ARMOR_NONE),
	MaxStrength(0),
	ImageData(0),
	RadarIcon(0)
{
	DimensionData = NULL;
}

/* `TYPE.H:318-620`'s `TechnoTypeClass`, byte for byte apart from the dropped
** virtuals. `Read_INI` is declared here and reduced in the stub: its shipped
** body is `TECHNO.CPP:6733-6802`, not this unit. */
class TechnoTypeClass : public ObjectTypeClass
{
	public:
		RemapType Remap;

		unsigned IsDoubleOwned:1;
		unsigned IsInvisible:1;
		unsigned IsLeader:1;
		unsigned IsScanner:1;
		unsigned IsNominal:1;
		unsigned IsTheater:1;
		unsigned IsTurretEquipped:1;
		unsigned IsRepairable:1;
		unsigned IsCrew:1;
		unsigned IsRemappable:1;
		unsigned IsCloakable:1;
		unsigned IsSelfHealing:1;
		unsigned IsExploding:1;

		MZoneType MZone;
		LEPTON ThreatRange;
		int MaxPassengers;
		int SightRange;
		int Cost;
		unsigned Level;
		int32_t Prerequisite;
		int Risk, Reward;
		MPHType MaxSpeed;
		SpeedType Speed;
		int MaxAmmo;
		int32_t Ownable;
		void const * CameoData;
		int Rotation;
		int ROT;
		WeaponTypeClass const * PrimaryWeapon;
		WeaponTypeClass const * SecondaryWeapon;
		int HorizontalOffset;
		int VerticalOffset;
		int PrimaryOffset;
		int PrimaryLateral;
		int SecondaryOffset;
		int SecondaryLateral;
		int Points;

		TechnoTypeClass(
				RTTIType rtti,
				int id,
				int name,
				char const * ininame,
				RemapType remap,
				int verticaloffset,
				int primaryoffset,
				int primarylateral,
				int secondaryoffset,
				int secondarylateral,
				bool is_nominal,
				bool is_stealthy,
				bool is_selectable,
				bool is_legal_target,
				bool is_insignificant,
				bool is_immune,
				bool is_theater,
				bool is_turret_equipped,
				bool is_remappable,
				bool is_footprint,
				int rotation,
				SpeedType speed,
				int horizontaloffset=0
				);

		bool Read_INI(CCINIClass & ini);

		void const * Get_Cameo_Data(void) const {return CameoData;}
		int Max_Passengers(void) const {return(MaxPassengers);}

		/* `TECHNO.CPP:149-152`: the four special shape pointers `One_Time`
		** fills. */
		static void const * WakeShapes;
		static void const * TurretShapes;
		static void const * SamShapes;
		static void const * MGunShapes;
};

/* `TECHNO.CPP:6332-6400`: the shipped initialiser list, verbatim. */
inline TechnoTypeClass::TechnoTypeClass(
		RTTIType rtti,
		int id,
		int name,
		char const * ininame,
		RemapType remap,
		int verticaloffset,
		int primaryoffset,
		int primarylateral,
		int secondaryoffset,
		int secondarylateral,
		bool is_nominal,
		bool is_stealthy,
		bool is_selectable,
		bool is_legal_target,
		bool is_insignificant,
		bool is_immune,
		bool is_theater,
		bool is_turret_equipped,
		bool is_remappable,
		bool is_footprint,
		int rotation,
		SpeedType speed,
		int horizontaloffset) :
	ObjectTypeClass(	rtti,
							id,
							true,
							is_stealthy,
							is_selectable,
							is_legal_target,
							is_insignificant,
							is_immune,
							is_footprint,
							name,
							ininame),
	Remap(remap),
	IsDoubleOwned(false),
	IsInvisible(false),
	IsLeader(false),
	IsScanner(false),
	IsNominal(is_nominal),
	IsTheater(is_theater),
	IsTurretEquipped(is_turret_equipped),
	IsCrew(false),
	IsRepairable(true),
	IsRemappable(is_remappable),
	IsCloakable(false),
	IsSelfHealing(false),
	IsExploding(false),
	MZone(MZONE_NORMAL),
	ThreatRange(0),
	MaxPassengers(0),
	SightRange(0),
	Cost(0),
	Level(-1),
	Prerequisite(STRUCTF_NONE),
	Risk(0),Reward(0),
	MaxSpeed(MPH_IMMOBILE),
	Speed(speed),
	MaxAmmo(-1),
	Ownable(0),
	CameoData(NULL),
	Rotation(rotation),
	ROT(0),
	PrimaryWeapon(NULL),
	SecondaryWeapon(NULL),
	HorizontalOffset(horizontaloffset),
	VerticalOffset(verticaloffset),
	PrimaryOffset(primaryoffset),
	PrimaryLateral(primarylateral),
	SecondaryOffset(secondaryoffset),
	SecondaryLateral(secondarylateral),
	Points(0)
{
}

/* The declared reduction: `TechnoTypeClass::Read_INI` is `TECHNO.CPP`'s
** body, not this unit's. The stub records the call and answers the
** harness-scripted boolean, so both branches of `UnitTypeClass::Read_INI`'s
** own body are reachable. */
inline bool TechnoTypeClass::Read_INI(CCINIClass & ini)
{
	(void)ini;
	TechnoReadIniCalls++;
	return(TechnoReadIniAnswer);
}

/* `TYPE.H:846-1010`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class UnitTypeClass : public TechnoTypeClass
{
	public:
		unsigned IsCrateGoodie:1;
		unsigned IsCrusher:1;
		unsigned IsToHarvest:1;
		unsigned IsRadarEquipped:1;
		unsigned IsFireAnim:1;
		unsigned IsLockTurret:1;
		unsigned IsGigundo:1;
		unsigned IsAnimating:1;
		unsigned IsJammer:1;
		unsigned IsGapper:1;
		unsigned IsNoFireWhileMoving:1;

		UnitType Type;
		signed char TurretOffset;
		MissionType Mission;
		AnimType Explosion;
		int MaxSize;

		UnitTypeClass(
				UnitType type,
				int name,
				char const * ininame,
				AnimType exp,
				RemapType remap,
				int verticaloffset,
				int primaryoffset,
				int primarylateral,
				int secondaryoffset,
				int secondarylateral,
				bool is_goodie,
				bool is_nominal,
				bool is_crusher,
				bool is_harvest,
				bool is_stealthy,
				bool is_insignificant,
				bool is_turret_equipped,
				bool is_radar_equipped,
				bool is_fire_anim,
				bool is_lock_turret,
				bool is_gigundo,
				bool is_animating,
				bool is_jammer,
				bool is_gapper,
				int rotation,
				int toffset,
				MissionType order
				);

		static void * operator new(size_t);
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static UnitType From_Name(char const * name);
		static UnitTypeClass & As_Reference(UnitType type);
		static void Init(TheaterType) {};
		static void One_Time(void);

		bool Read_INI(CCINIClass & ini);
		void Dimensions(int & width, int & height) const;
		bool Create_And_Place(CELL cell, HousesType house) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		int Max_Pips(void) const;
		void Turret_Adjust(DirType dir, int & x, int & y) const;

		static const int Harvester_Dump_List[22];
		static const int Harvester_Load_List[9];
		static const int Harvester_Load_Count;
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block. Defined here so `sizeof(UnitTypeClass)` is known. */
inline UnitTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < UNIT_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < UNIT_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			UnitTypeClass * pointer =
				(UnitTypeClass *)(Storage.Bytes + index * (int)sizeof(UnitTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(UnitTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(UnitTypeClass));
		if (index >= 0 && index < UNIT_HEAP_CAPACITY) {
			if (FreeFlag[index]) {
				int oldcount = ActiveCount;
				ActiveCount--;
				FreeFlag[index] = false;
				for (int slot = 0; slot < oldcount; slot++) {
					if (ActivePointers[slot] == pointer) {
						for (int shift = slot; shift < ActiveCount; shift++) {
							ActivePointers[shift] = ActivePointers[shift+1];
						}
						break;
					}
				}
			}
		}
	}
	return(false);
}

#endif
