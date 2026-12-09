// TIBERIANDAWN/CDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass` and
// `TYPE.H:1457-1606`'s `TemplateTypeClass`, de-virtualised (the unit reaches
// no virtual dispatch).
#ifndef CDATA_TD_H
#define CDATA_TD_H

#include "cdatastub.h"

/* `TYPE.H:232-270`, with the shipped constructor body from
** `ABSTRACT.CPP:96-101`. */
class AbstractTypeClass
{
	public:
		char IniName[9];
		int Name;

		AbstractTypeClass(int name, char const * ini)
		{
			Name = name;
			strncpy((char *)IniName, ini, sizeof(IniName));
			((char &)IniName[sizeof(IniName)-1]) = '\0';
		};

		char const * Name_String(void) const {return(IniName);}
};

/* `TYPE.H:272-365`, with the shipped constructor body from
** `OBJECT.CPP:113-139`. */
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

		ObjectTypeClass(bool is_sentient,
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
		};

		void const * Get_Image_Data(void) const {return ImageData;};
};

/* `TYPE.H:1457-1606`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. */
class TemplateTypeClass : public ObjectTypeClass
{
	public:
		TemplateType Type;
		unsigned char Theater;
		LandType Land;
		int FullName;
		unsigned char Width,Height;
		LandType AltLand;
		char const *AltIcons;

		TemplateTypeClass(
			TemplateType iconset,
			int theater,
			char const *ininame,
			int fullname,
			LandType land,
			int width,
			int height,
			LandType altland,
			char const *alticons);

		static TemplateType  From_Name(char const *name);
		static TemplateTypeClass const &  As_Reference(TemplateType type) {return *Pointers[type];};
		static void  Init(TheaterType theater);
		static void One_Time(void);
		static void Prep_For_Add(void);

		bool  Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		ObjectClass *  Create_One_Of(HouseClass *) const;
		short const *  Occupy_List(bool placement=false) const;

	private:
		static TemplateTypeClass const * const Pointers[TEMPLATE_COUNT];
};

#endif
