// REDALERT/SDATA.CPP's declarations: `TYPE.H:44-107`'s `AbstractTypeClass`,
// `TYPE.H:180-267`'s `ObjectTypeClass` and `TYPE.H:1995-2049`'s
// `SmudgeTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef SDATA_H
#define SDATA_H

#include "sdatastub.h"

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

/* `TYPE.H:180-267`'s `ObjectTypeClass`, with the shipped constructor body
** from `OBJECT.CPP:2173-2204` (`DimensionData` is set in the body). */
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
		struct Rect * DimensionData;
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

		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `OBJECT.CPP:2173-2204`: the shipped initialiser list and the
** `DimensionData = NULL` body write. `GraphicName` is not initialised by the
** shipped constructor; the static records are zero-filled first. */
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

class HouseClass;

/* `TYPE.H:1995-2049`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class SmudgeTypeClass : public ObjectTypeClass
{
	public:
		SmudgeType Type;
		int Width;
		int Height;
		unsigned IsCrater:1;
		unsigned IsBib:1;

		SmudgeTypeClass(
			SmudgeType smudge,
			char const * ininame,
			int fullname,
			int width,
			int height,
			bool isbib,
			bool iscrater
			);

		static void * operator new(size_t);
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static SmudgeType From_Name(char const * name);
		static SmudgeTypeClass & As_Reference(SmudgeType type);
		static void Init(TheaterType);
		static void One_Time(void);

		bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		void Draw_It(int x, int y, int data) const;
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block, and the first-false-flag scan is `BooleanVectorClass::First_False`
** (`VECTOR.H:371-382`). Defined here so `sizeof(SmudgeTypeClass)` is known. */
inline SmudgeTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < SMUDGE_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < SMUDGE_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			SmudgeTypeClass * pointer =
				(SmudgeTypeClass *)(Storage.Bytes + index * (int)sizeof(SmudgeTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(SmudgeTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(SmudgeTypeClass));
		if (index >= 0 && index < SMUDGE_HEAP_CAPACITY) {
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
