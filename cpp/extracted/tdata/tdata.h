// REDALERT/TDATA.CPP's declarations: `TYPE.H:44-107`'s
// `AbstractTypeClass`, `TYPE.H:180-267`'s `ObjectTypeClass` and
// `TYPE.H:1534-1612`'s `TerrainTypeClass`, de-virtualised (the unit reaches no
// virtual dispatch: the rest are the module's own definitions).
#ifndef TDATA_H
#define TDATA_H

#include "tdatastub.h"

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

/* `TYPE.H:1534-1612`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class TerrainTypeClass : public ObjectTypeClass
{
	public:
		TerrainType Type;
		COORDINATE CenterBase;
		int Theater;
		unsigned IsWaterBased:1;

		TerrainTypeClass(
				TerrainType terrain,
				int theater,
				COORDINATE centerbase,
				bool is_immune,
				bool is_water,
				char const * ininame,
				int fullname,
				short const * occupy,
				short const * overlap);

		static void * operator new(size_t);
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static TerrainType From_Name(char const * name);
		static TerrainTypeClass & As_Reference(TerrainType type);
		static void Init(TheaterType theater = THEATER_TEMPERATE);
		static void One_Time(void);

		COORDINATE Coord_Fixup(COORDINATE coord) const;
		bool Create_And_Place(CELL cell, HousesType house) const;
		class HouseClass;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;

	private:
		short const * Occupy;
		short const * Overlap;
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block. Defined here so `sizeof(TerrainTypeClass)` is known. */
inline TerrainTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < TERRAIN_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < TERRAIN_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			TerrainTypeClass * pointer =
				(TerrainTypeClass *)(Storage.Bytes + index * (int)sizeof(TerrainTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(TerrainTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(TerrainTypeClass));
		if (index >= 0 && index < TERRAIN_HEAP_CAPACITY) {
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
