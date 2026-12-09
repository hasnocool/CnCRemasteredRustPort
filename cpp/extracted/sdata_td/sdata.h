// TIBERIANDAWN/SDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass` and
// `TYPE.H:1952-2005`'s `SmudgeTypeClass`, de-virtualised (the unit reaches no
// virtual dispatch: `As_Reference` is the shipped inline and the rest are the
// module's own definitions).
#ifndef SDATA_TD_H
#define SDATA_TD_H

#include "sdatastub.h"

/* `TYPE.H:232-270`: the nine-byte INI name and the text id. The shipped
** virtuals (`What_Am_I`, `Coord_Fixup`, `Full_Name`, `Get_Ownable`) are not
** reached by this unit. */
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
};

/* `TYPE.H:272-365`: the eight one-bit flags, armor, strength and the two
** imagery pointers. The shipped constructor body is `OBJECT.CPP:113-139`. */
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

/* `TYPE.H:1952-2005`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. The shipped `FullName` field is present
** (and never written by this unit's constructor) so the layout stays the
** shipped one. */
class SmudgeTypeClass : public ObjectTypeClass
{
	public:
		SmudgeType Type;
		int FullName;
		int Width;
		int Height;
		unsigned IsCrater:1;
		unsigned IsBib:1;

		SmudgeTypeClass(
			SmudgeType smudge,
			char const *ininame,
			int fullname,
			int width,
			int height,
			bool isbib,
			bool iscrater
			);

		static SmudgeType From_Name(char const *name);
		static SmudgeTypeClass const & As_Reference(SmudgeType type) {return *Pointers[type];};
		static void Init(TheaterType);
		static void One_Time(void);

		bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;
		class HouseClass;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		void Draw_It(int x, int y, int data) const;

	private:
		static SmudgeTypeClass const * const Pointers[SMUDGE_COUNT];
};

#endif
