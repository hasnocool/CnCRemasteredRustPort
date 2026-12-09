// The closure `LINK.CPP` needs from the object model.
//
// `REDALERT/LINK.CPP` is the doubly linked list every ordered subsystem in the
// game is built on: gadgets, carryovers, the radio, the object model itself.
// It includes `function.h`, the umbrella, and measured, the umbrella
// contributes **one name** to this unit's live code: `NoInitClass`, the tag
// type the shipped header names in `LinkClass(NoInitClass const &)`. Everything
// else the umbrella carries is unreachable from the unit.
//
// So the umbrella is dropped and that one name is transcribed here from
// `FUNCTION.H:187-192`, exactly as the shipped header spells it -- a tag with a
// no-op call operator, used only to select the constructor that initializes no
// data members (the vtable pointer aside, which is the compiler's business).
#ifndef LINKSTUB_H
#define LINKSTUB_H

struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* The second thing the umbrella supplied: `NULL`, which `Add_Head` and
** `Add_Tail` assign to the pointers. Spelled as the SDK's zero, so the
** translator sees the constant the shipped code means. */
#define NULL 0

#endif
