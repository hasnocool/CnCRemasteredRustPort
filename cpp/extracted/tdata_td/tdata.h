// TIBERIANDAWN/TDATA.CPP's declarations: `TYPE.H:232-270`'s
// `AbstractTypeClass`, `TYPE.H:272-365`'s `ObjectTypeClass` and
// `TYPE.H:1360-1432`'s `TerrainTypeClass`, de-virtualised (the unit reaches no
// virtual dispatch: `As_Reference`, `One_Time` and `Coord_Fixup` are the
// shipped inline bodies and the rest are the module's own definitions).
#ifndef TDATA_TD_H
#define TDATA_TD_H

#include "tdatastub.h"

/* `TYPE.H:232-270`: the nine-byte INI name and the text id. The shipped
** virtuals (`What_Am_I`, `Full_Name`, `Get_Ownable`) are not reached by this
** unit. */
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

/* `TYPE.H:1360-1432`, verbatim apart from the dropped virtuals and the
** `SCENARIO_EDITOR`-only `Display`. The shipped `short FullName` field is
** present (and never written by this unit's constructor) so the layout stays
** the shipped one. */
class TerrainTypeClass : public ObjectTypeClass
{
	public:
		TerrainType Type;

		unsigned IsDestroyable:1;
		unsigned IsTransformable:1;
		unsigned IsTiberiumSpawn:1;

		short FullName;
		COORDINATE CenterBase;
		unsigned char Theater;

		TerrainTypeClass(
				TerrainType terrain,
				int theater,
				COORDINATE centerbase,
				bool is_spawn,
				bool is_destroyable,
				bool is_transformable,
				bool is_flammable,
				bool is_crushable,
				bool is_selectable,
				bool is_legal_target,
				bool is_insignificant,
				bool is_immune,
				char const *ininame,
				int fullname,
				unsigned short strength,
				ArmorType armor,
				short const *occupy,
				short const *overlap);

		static TerrainType From_Name(char const *name);
		static TerrainTypeClass const & As_Reference(TerrainType type) {return *Pointers[type];};
		static void Init(TheaterType theater = THEATER_TEMPERATE);
		static void One_Time(void) {};

		COORDINATE Coord_Fixup(COORDINATE coord) const {return coord & 0xFF00FF00L;};
		bool Create_And_Place(CELL cell, HousesType house) const;
		class HouseClass;
		ObjectClass * Create_One_Of(HouseClass *) const;
		short const * Occupy_List(bool placement=false) const;
		short const * Overlap_List(void) const;

	private:
		short const *Occupy;
		short const *Overlap;

		static TerrainTypeClass const * const Pointers[TERRAIN_COUNT];
};

#endif
