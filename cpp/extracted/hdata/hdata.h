// REDALERT/HDATA.CPP's declarations: `TYPE.H:50-179`'s `AbstractTypeClass`
// and `HouseTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef HDATA_H
#define HDATA_H

#include "hdatastub.h"

/* `TYPE.H:50-107`'s `AbstractTypeClass`, with the shipped constructor body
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

/* `TYPE.H:102-179`'s `HouseTypeClass`, byte for byte apart from the dropped
** `virtual` on `Read_INI` (the unit defines it; nothing dispatches it here)
** and the unused `NoInitClass` constructor. */
class HouseTypeClass : public AbstractTypeClass
{
	public:
		HousesType House;
		char Suffix[_MAX_EXT];
		unsigned Lemon;
		PlayerColorType RemapColor;
		char Prefix;
		fixed FirepowerBias;
		fixed GroundspeedBias;
		fixed AirspeedBias;
		fixed ArmorBias;
		fixed ROFBias;
		fixed CostBias;
		fixed BuildSpeedBias;

		HouseTypeClass(HousesType house,
							char const * ini,
							int fullname,
							char const * ext,
							int lemon,
							PlayerColorType remapcolor,
							char prefix);

		unsigned char const * Remap_Table(void) const;

		static void * operator new(size_t);
		static void operator delete(void * ptr);

		static HousesType From_Name(char const * name);
		static HouseTypeClass & As_Reference(HousesType house);
		static void One_Time(void);
		static void Init_Heap(void);

		bool Read_INI(CCINIClass & ini);
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block, and the first-false-flag scan is `BooleanVectorClass::First_False`
** (`VECTOR.H:371-382`). Defined here so `sizeof(HouseTypeClass)` is known. */
inline HouseTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < HOUSE_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < HOUSE_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			HouseTypeClass * pointer =
				(HouseTypeClass *)(Storage.Bytes + index * (int)sizeof(HouseTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(HouseTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(HouseTypeClass));
		if (index >= 0 && index < HOUSE_HEAP_CAPACITY) {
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
