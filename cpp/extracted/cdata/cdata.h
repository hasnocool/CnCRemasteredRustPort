// REDALERT/CDATA.CPP's declarations: `TYPE.H:50-100`'s
// `AbstractTypeClass`, `TYPE.H:180-317`'s `ObjectTypeClass` and
// `TYPE.H:1607-1668`'s `TemplateTypeClass`, de-virtualised (the unit reaches
// no virtual dispatch).
#ifndef CDATA_H
#define CDATA_H

#include "cdatastub.h"

/* `TYPE.H:50-100`, with the shipped constructor body from
** `ABSTRACT.CPP:131-138`. */
class AbstractTypeClass
{
	public:
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;

		AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini)
		{
			RTTI = rtti;
			ID = id;
			FullName = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name(void) const {return(IniName);}
};

/* `TYPE.H:180-317`, with the shipped constructor body from
** `OBJECT.CPP:2173-2208`. */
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
								) :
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
		};

		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `TYPE.H:1607-1668`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class TemplateTypeClass : public ObjectTypeClass
{
	public:
		TemplateType Type;
		unsigned char Theater;
		unsigned char Width,Height;

		TemplateTypeClass(
			TemplateType iconset,
			int theater,
			char const * ininame,
			int fullname);

		static void * operator new(size_t);
		static void * operator new(size_t , void * ptr) {return(ptr);};
		static void operator delete(void * ptr);

		static void Init_Heap(void);
		static TemplateType From_Name(char const * name);
		static TemplateTypeClass & As_Reference(TemplateType type);
		static void Init(TheaterType theater);
		static void One_Time(void);
		static void Prep_For_Add(void);

		COORDINATE Coord_Fixup(COORDINATE coord) const;
		bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		LandType Land_Type(int icon) const;
};

/* `HEAP.H:171-190`'s `TFixedIHeapClass<TemplateTypeClass>`, reduced to the
** surface this unit reaches. The storage is raw so the class needs no default
** constructor. */
class TemplateHeap
{
	public:
		TemplateHeap(void) : ActiveCount(0) {
			for (int index = 0; index < TEMPLATE_HEAP_CAPACITY; index++) {
				FreeFlag[index] = true;
				ActivePointers[index] = NULL;
			}
		};

		TemplateTypeClass * Alloc(void);
		int Free(TemplateTypeClass * pointer);
		TemplateTypeClass * Ptr(int index) const {
			return(ActivePointers[index]);
		};
		int Count(void) const {return(ActiveCount);}

	private:
		unsigned char Storage[TEMPLATE_HEAP_CAPACITY
			* sizeof(TemplateTypeClass)];
		bool FreeFlag[TEMPLATE_HEAP_CAPACITY];
		TemplateTypeClass * ActivePointers[TEMPLATE_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:232`. */
extern TemplateHeap TemplateTypes;

#endif
