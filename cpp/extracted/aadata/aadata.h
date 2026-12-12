#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// REDALERT/AADATA.CPP's declarations: `TYPE.H:50-110`'s `AbstractTypeClass`,
// `TYPE.H:180-267`'s `ObjectTypeClass`, `TYPE.H:318-560`'s
// `TechnoTypeClass` and `TYPE.H:1263-1340`'s `AircraftTypeClass`,
// de-virtualised (the unit reaches no virtual dispatch).
#ifndef AADATA_H
#define AADATA_H

#include "aadatasub.h"

/* `TYPE.H:50-110`'s `AbstractTypeClass`, with the shipped constructor body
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

		AbstractTypeClass(NoInitClass const & ) {};

		char const * Name(void) const {return(IniName);}
};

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

		ObjectTypeClass(NoInitClass const & x) : AbstractTypeClass(x) {};

		char const * Graphic_Name(void) const {if (GraphicName[0] != '\0') return(GraphicName); return(Name());}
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

/* `TYPE.H:318-560`'s `TechnoTypeClass`, byte for byte apart from the dropped
** virtuals and the `NoInitClass` copy constructor. */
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
		cnc_long Prerequisite;
		int Risk,Reward;
		MPHType MaxSpeed;
		SpeedType Speed;
		int MaxAmmo;
		cnc_long Ownable;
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

		TechnoTypeClass(NoInitClass const & x) : ObjectTypeClass(x) {}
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

		int Max_Passengers(void) const {return(MaxPassengers);}
};

/* `TECHNO.CPP:6332-6400`: the shipped initialiser list. */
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

/* `TYPE.H:1263-1340`'s `AircraftTypeClass`, byte for byte apart from the
** dropped virtuals and the `NoInitClass` copy constructor. */
class AircraftTypeClass : public TechnoTypeClass
{
	public:
		unsigned IsFixedWing:1;
		unsigned IsLandable:1;
		unsigned IsRotorEquipped:1;
		unsigned IsRotorCustom:1;

		AircraftType Type;
		MissionType Mission;
		StructType Building;
		int LandingSpeed;

		AircraftTypeClass(NoInitClass const & x) : TechnoTypeClass(x) {}
		AircraftTypeClass(
				AircraftType airtype,
				int name,
				char const * ininame,
				int verticaloffset,
				int primaryoffset,
				int primarylateral,
				bool is_fixedwing,
				bool is_rotorequipped,
				bool is_rotorcustom,
				bool is_landable,
				bool is_stealthy,
				bool is_selectable,
				bool is_legal_target,
				bool is_insignificant,
				bool is_immune,
				StructType building,
				int landingspeed,
				int rotation,
				MissionType deforder);

		static void * operator new(size_t);
		static void * operator new(size_t , void * ptr) {return(ptr);};
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static AircraftType From_Name(char const * name);
		static AircraftTypeClass & As_Reference(AircraftType a);
		static void Init(TheaterType ) {};
		static void One_Time(void);
		static void Prep_For_Add(void);

		void Dimensions(int &width, int &height) const;
		bool Create_And_Place(CELL, HousesType) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;
		int Max_Pips(void) const;

		static void const * LRotorData;
		static void const * RRotorData;
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block. Defined here so `sizeof(AircraftTypeClass)` is known. */
inline AircraftTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < AIRCRAFT_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < AIRCRAFT_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			AircraftTypeClass * pointer =
				(AircraftTypeClass *)(Storage.Bytes + index * (int)sizeof(AircraftTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(AircraftTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(AircraftTypeClass));
		if (index >= 0 && index < AIRCRAFT_HEAP_CAPACITY) {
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
