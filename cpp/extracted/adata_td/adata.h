// TIBERIANDAWN/ADATA.CPP's declarations: `TYPE.H:232-264`'s
// `AbstractTypeClass`, `TYPE.H:272-387`'s `ObjectTypeClass` and
// `TYPE.H:1528-1684`'s `AnimTypeClass`, with the shipped constructor bodies
// and the virtuals the unit never dispatches dropped.
#ifndef ADATA_TD_H
#define ADATA_TD_H

#include "adatastub.h"

/* `TYPE.H:232-264`: the nine-byte INI name and the text id. The shipped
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

/* `TYPE.H:272-387`: the eight one-bit flags, armor, strength and the two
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

/* `TYPE.H:1528-1684`, verbatim apart from the dropped virtuals. */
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

		AnimType Type;
		int Size;
		int Biggest;
		unsigned int Damage;
		unsigned char Delay;
		int Start;
		int LoopStart;
		int LoopEnd;
		int Stages;
		char Loops;
		VocType Sound;
		AnimType ChainTo;
		int VirtualStages;
		int VirtualScale;
		AnimType VirtualAnim;

		AnimTypeClass(AnimType anim,
							char const *name,
							int size,
							int biggest,
							bool isnormal,
							bool iswhite,
							bool isscorcher,
							bool iscrater,
							bool issticky,
							bool ground,
							bool istrans,
							bool isflame,
							unsigned int damage,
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
							AnimType virtualanim=ANIM_NONE);

		static AnimTypeClass const & As_Reference(AnimType type) {
			return *Pointers[type];
		};
		static void Init(TheaterType) {};
		static void One_Time(void);

	private:
		static AnimTypeClass const * const Pointers[ANIM_COUNT];
};

#endif
