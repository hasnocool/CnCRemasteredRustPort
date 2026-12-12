#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// REDALERT/BDATA.CPP's declarations: `TYPE.H:50-110`'s `AbstractTypeClass`,
// `TYPE.H:180-314`'s `ObjectTypeClass`, `TYPE.H:318-592`'s
// `TechnoTypeClass` and `TYPE.H:593-830`'s `BuildingTypeClass`, with the
// shipped constructor bodies and the virtuals the unit never dispatches
// dropped.
#ifndef BDATA_H
#define BDATA_H

#include "bdatastub.h"

/* `TYPE.H:50-110`, with the shipped constructor body `ABSTRACT.CPP:131-138`. */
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
		int Full_Name(void) const {return(FullName);}
};

/* `TYPE.H:180-314`, with the shipped constructor body `OBJECT.CPP:2173-2204`. */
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

		ObjectTypeClass(NoInitClass const & x) : AbstractTypeClass(x) {}

		ObjectTypeClass(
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
			DimensionData(0),
			RadarIcon(0)
		{
		};

		char const * Graphic_Name(void) const {
			if (GraphicName[0] != '\0') return(GraphicName);
			return(Name());
		}
};

/* `TYPE.H:318-592`, with the shipped constructor body `TECHNO.CPP:6325-6408`
** and the three out-of-line bodies the unit reaches (`TECHNO.CPP:6426-6429`,
** `:6576-6579`, `:6733-6800`). */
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
		int Risk, Reward;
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
				int horizontaloffset=0) :
			ObjectTypeClass(rtti,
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

		int Raw_Cost(void) const {return(Cost);}
		int Cost_Of(void) const {return(Cost);}
		int Full_Name(void) const {return(AbstractTypeClass::Full_Name());}

		bool Read_INI(CCINIClass & ini)
		{
			if (ini.Is_Present(Name())) {
				IsDoubleOwned = ini.Get_Bool(Name(), "DoubleOwned", IsDoubleOwned);
				ThreatRange = ini.Get_Lepton(Name(), "GuardRange", ThreatRange);
				IsExploding = ini.Get_Bool(Name(), "Explodes", IsExploding);
				PrimaryWeapon = WeaponTypeClass::As_Pointer(ini.Get_WeaponType(Name(), "Primary", PrimaryWeapon != NULL ? (WeaponType)(PrimaryWeapon->ID) : WEAPON_NONE));
				SecondaryWeapon = WeaponTypeClass::As_Pointer(ini.Get_WeaponType(Name(), "Secondary", SecondaryWeapon != NULL ? (WeaponType)(SecondaryWeapon->ID) : WEAPON_NONE));
				IsCloakable = ini.Get_Bool(Name(), "Cloakable", IsCloakable);
				IsCrushable = ini.Get_Bool(Name(), "Crushable", IsCrushable);
				IsScanner = ini.Get_Bool(Name(), "Sensors", IsScanner);
				Armor = ini.Get_ArmorType(Name(), "Armor", Armor);
				Prerequisite = ini.Get_Buildings(Name(), "Prerequisite", Prerequisite);
				MaxStrength = ini.Get_Int(Name(), "Strength", MaxStrength);
				SightRange = ini.Get_Int(Name(), "Sight", SightRange);
				Level = ini.Get_Int(Name(), "TechLevel", Level);
				MaxSpeed = MPHType(_Scale_To_256(ini.Get_Int(Name(), "Speed", fixed(MaxSpeed, 256) * 100)));
				Cost = ini.Get_Int(Name(), "Cost", Cost);
				MaxAmmo = ini.Get_Int(Name(), "Ammo", MaxAmmo);
				Risk = Reward = Points = ini.Get_Int(Name(), "Points", Points);
				Ownable = ini.Get_Owners(Name(), "Owner", Ownable);
				IsCrew = ini.Get_Bool(Name(), "Crewed", IsCrew);
				IsRepairable = ini.Get_Bool(Name(), "Repairable", IsRepairable);
				IsInvisible = ini.Get_Bool(Name(), "Invisible", IsInvisible);
				IsSelfHealing = ini.Get_Bool(Name(), "SelfHealing", IsSelfHealing);
				ROT = ini.Get_Int(Name(), "ROT", ROT);
				MaxPassengers = ini.Get_Int(Name(), "Passengers", MaxPassengers);
				ini.Get_String(Name(), "Image", GraphicName, GraphicName, sizeof(GraphicName));

				IsLeader = false;
				if (PrimaryWeapon != NULL && PrimaryWeapon->Attack > 0) {
					IsLeader = true;
				}
				if (PrimaryWeapon != NULL && PrimaryWeapon->WarheadPtr != NULL && PrimaryWeapon->WarheadPtr->IsWallDestroyer) {
					MZone = MZONE_DESTROYER;
				}
				if (Speed == SPEED_FLOAT) {
					MZone = MZONE_WATER;
				}
				return(true);
			}
			return(false);
		}
};

/* `TYPE.H:593-830`, with the shipped constructor body `BDATA.CPP:2776-2880`. */
class BuildingTypeClass : public TechnoTypeClass
{
	public:
		unsigned IsBase:1;
		unsigned IsFake:1;
		unsigned IsBibbed:1;
		unsigned IsWall:1;
		unsigned IsSimpleDamage:1;
		unsigned IsCaptureable:1;
		unsigned IsRegulated:1;
		unsigned IsPowered:1;
		unsigned IsUnsellable:1;

		FacingType FoundationFace;
		int Adjacent;
		RTTIType ToBuild;
		COORDINATE ExitCoordinate;
		short const * ExitList;
		StructType Type;
		DirType StartFace;
		int Capacity;
		int Power;
		int Drain;
		BSizeType Size;

		typedef struct {
			int Start;
			int Count;
			int Rate;
		} AnimControlType;
		AnimControlType Anims[BSTATE_COUNT];

		BuildingTypeClass(NoInitClass const & x) : TechnoTypeClass(x) {}

		BuildingTypeClass(
				StructType type,
				int name,
				char const * ininame,
				FacingType foundation,
				COORDINATE exitpoint,
				RemapType remap,
				int verticaloffset,
				int primaryoffset,
				int primarylateral,
				bool is_fake,
				bool is_regulated,
				bool is_nominal,
				bool is_wall,
				bool is_simpledamage,
				bool is_stealthy,
				bool is_selectable,
				bool is_legal_target,
				bool is_insignificant,
				bool is_theater,
				bool is_turret_equipped,
				bool is_remappable,
				RTTIType tobuild,
				DirType sframe,
				BSizeType size,
				short const * exitlist,
				short const * sizelist,
				short const * overlap);

		operator StructType(void) const {return(Type);};

		static void * operator new(size_t);
		static void * operator new(size_t , void * ptr) {return(ptr);};
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static BuildingTypeClass & As_Reference(StructType type);
		static StructType From_Name(char const * name);
		static void Init(TheaterType theater);
		static void One_Time(void);

		int Width(void) const;
		int Height(bool bib=false) const;

		int Full_Name(void) const;
		bool Read_INI(CCINIClass & ini);
		bool Flush_For_Placement(CELL cell, HouseClass * house) const;
		int Cost_Of(void) const;
		COORDINATE Coord_Fixup(COORDINATE coord) const;
		int Max_Pips(void) const;
		void Dimensions(int &width, int &height) const;
		bool Create_And_Place(CELL cell, HousesType house) const;
		ObjectClass * Create_One_Of(HouseClass * house) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;
		void const * Get_Buildup_Data(void) const {return(BuildupData);};

		bool Is_Factory(void) const {return(ToBuild != RTTI_NONE);}
		int Raw_Cost(void) const;
		bool Bib_And_Offset(SmudgeType & bib, CELL & cell) const;

		static void const * WarFactoryOverlay;

		short const * OccupyList;
		short const * OverlapList;
		void const * BuildupData;

	private:
		void Init_Anim(BStateType state, int start, int count, int rate) const;
};

/* `HEAP.H:171-193`'s `TFixedIHeapClass<BuildingTypeClass>`: the bounded heap
** `Init_Heap` copies the 89 records onto. */
inline BuildingTypeClass * TFixedIHeapClass::Alloc(void)
{
	if (ActiveCount < BUILDING_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < BUILDING_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			BuildingTypeClass * pointer =
				(BuildingTypeClass *)(Storage.Bytes + index * (int)sizeof(BuildingTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(BuildingTypeClass * pointer)
{
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(BuildingTypeClass));
		if (index >= 0 && index < BUILDING_HEAP_CAPACITY) {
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
