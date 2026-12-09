// REDALERT/ADATA.CPP's declarations: `TYPE.H:50-110`'s `AbstractTypeClass`,
// `TYPE.H:180-267`'s `ObjectTypeClass` and `TYPE.H:1662-1900`'s
// `AnimTypeClass`, de-virtualised (the unit reaches no virtual dispatch).
#ifndef ADATA_H
#define ADATA_H

#include "adatastub.h"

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
								int name,
								char const * ini
								);

		ObjectTypeClass(NoInitClass const & x) : AbstractTypeClass(x) {};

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
						int name,
						char const * ini) :
	AbstractTypeClass(rtti, id, name, ini),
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

/* `TYPE.H:1662-1900`'s `AnimTypeClass`, byte for byte apart from the dropped
** virtuals and the `NoInitClass` copy constructor. */
char const * Anim_Name(AnimType anim);

class AnimTypeClass : public ObjectTypeClass
{
	public:
		unsigned IsNormalized:1;
		unsigned IsGroundLayer:1;
		unsigned IsTranslucent:1;
		unsigned IsWhiteTrans:1;
		unsigned IsFlameThrower:1;
		unsigned IsScorcher:1;
		unsigned IsCraterForming:1;
		unsigned IsSticky:1;
		unsigned IsTheater:1;

		AnimType Type;
		int Size;
		int Biggest;
		fixed Damage;
		int Delay;
		int Start;
		int LoopStart;
		int LoopEnd;
		int Stages;
		int Loops;
		VocType Sound;
		AnimType ChainTo;
		int VirtualStages;
		int VirtualScale;
		char const * VirtualName;
		AnimType VirtualAnim;

		AnimTypeClass(AnimType anim,
							char const * name,
							int size,
							int biggest,
							bool istheater,
							bool isnormal,
							bool iswhite,
							bool isscorcher,
							bool iscrater,
							bool issticky,
							bool ground,
							bool istrans,
							bool isflame,
							fixed damage,
							int delaytime,
							int start,
							int loopstart,
							int loopend,
							int stages,
							int loops,
							VocType sound,
							AnimType chainto,
							int virtualstages=-1,
							int virtualscale=0x100,
							char const * virtualname=NULL,
							AnimType virtualanim=ANIM_NONE);

		AnimTypeClass(NoInitClass const & x) : ObjectTypeClass(x) {};

		static void Init_Heap(void);
		static void * operator new(size_t);
		static void * operator new(size_t , void * ptr) {return(ptr);};
		static void operator delete(void * ptr);

		static AnimTypeClass & As_Reference(AnimType type);
		static void Init(TheaterType theater);
		static void One_Time(void);

		bool Create_And_Place(CELL , HousesType =HOUSE_NONE) const {return false;};
		ObjectClass * Create_One_Of(HouseClass *) const {return 0;};
};

/* `HEAP.CPP:222-293`, `:446-478`: the bounded slot replaces the free-store
** block. Defined here so `sizeof(AnimTypeClass)` is known. */
inline AnimTypeClass * TFixedIHeapClass::Alloc(void) {
	if (ActiveCount < ANIM_HEAP_CAPACITY) {
		int index = -1;
		for (int scan = 0; scan < ANIM_HEAP_CAPACITY; scan++) {
			if (!FreeFlag[scan]) {
				index = scan;
				break;
			}
		}
		if (index != -1) {
			ActiveCount++;
			FreeFlag[index] = true;
			AnimTypeClass * pointer =
				(AnimTypeClass *)(Storage.Bytes + index * (int)sizeof(AnimTypeClass));
			ActivePointers[ActiveCount-1] = pointer;
			return(pointer);
		}
	}
	return(0);
}

inline int TFixedIHeapClass::Free(AnimTypeClass * pointer) {
	if (pointer && ActiveCount) {
		int index = (int)(((unsigned char *)pointer - Storage.Bytes)
			/ (int)sizeof(AnimTypeClass));
		if (index >= 0 && index < ANIM_HEAP_CAPACITY) {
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
