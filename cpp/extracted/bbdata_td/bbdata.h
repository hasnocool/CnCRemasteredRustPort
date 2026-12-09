// TIBERIANDAWN/BBDATA.CPP's declarations: `TYPE.H:232-1310`'s
// `AbstractTypeClass`, `ObjectTypeClass` and `BulletTypeClass`, with the
// shipped constructor bodies and the virtuals the unit never dispatches
// dropped.
#ifndef BBDATA_TD_H
#define BBDATA_TD_H

#include "bbdatastub.h"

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
};

/* `TYPE.H:1195-1310`, verbatim apart from the dropped virtuals. */
class BulletTypeClass : public ObjectTypeClass
{
	public:
		unsigned IsHigh:1;
		unsigned IsArcing:1;
		unsigned IsHoming:1;
		unsigned IsDropping:1;
		unsigned IsInvisible:1;
		unsigned IsProximityArmed:1;
		unsigned IsFlameEquipped:1;
		unsigned IsFueled:1;
		unsigned IsFaceless:1;
		unsigned IsInaccurate:1;
		unsigned IsTranslucent:1;
		unsigned IsAntiAircraft:1;

		BulletType Type;
		MPHType MaxSpeed;
		WarheadType Warhead;
		AnimType Explosion;
		unsigned char ROT;
		int Arming;
		int Range;

		BulletTypeClass(
			BulletType type,
			char const *ininame,
			bool is_high,
			bool is_homing,
			bool is_arcing,
			bool is_dropping,
			bool is_invisible,
			bool is_proximity_armed,
			bool is_flame_equipped,
			bool is_fueled,
			bool is_faceless,
			bool is_inaccurate,
			bool is_translucent,
			bool is_antiair,
			int arming,
			int range,
			MPHType maxspeed,
			unsigned rot,
			WarheadType warhead,
			AnimType explosion);

		static BulletTypeClass const & As_Reference(BulletType type) {
			return(*Pointers[type]);
		};
		static void One_Time(void);

	private:
		static BulletTypeClass const * const Pointers[BULLET_COUNT];
};

#endif
