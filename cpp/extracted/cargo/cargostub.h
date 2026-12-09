// The closure `cargo.cpp` needs from the object model, flattened.
//
// `REDALERT/CARGO.CPP` is 39 own live lines: `Attach`, `Detach_Object` and
// `Attached_Object` (the `CHEAT_KEYS` `Debug_Dump` is not in the shipped
// preprocessor input). It includes `function.h`, the umbrella that pulls in the
// whole object model, but its live lines reach exactly these names through it:
//
//   * `FootClass` -- the object held, and the type `CargoHold` stores.
//   * `ObjectClass::Next` -- the intrusive singly-linked list pointer the three
//     members walk and splice (`OBJECT.H:127`).
//   * `TechnoClass` -- only as the type `Detach_Object` names for the object
//     `Attached_Object` returns; it reaches no member of its own beyond `Next`.
//   * `ObjectClass::Limbo()` -- the one call `Attach` makes on the incoming
//     object before splicing it (`OBJECT.CPP:1456`).
//   * `NoInitClass` -- the second `CargoClass` constructor's parameter.
//
// The shipped chain is `ObjectClass -> TechnoClass -> FootClass` with the
// pointer inherited from the root. The unit reaches only `Next` and `Limbo`, so
// the stub flattens that whole chain into one class: `ObjectClass` and
// `TechnoClass` are aliases of the flattened `FootClass`. This is exactly what
// the de-virtualized closure needs -- no other base member is named -- and it
// keeps the intrusive list layout (a pointer at offset zero) that the shipped
// upcasts and downcasts assume.
//
// `Limbo` records the call and puts the object in limbo. The shipped body also
// unlinks the object from the map and the logic list, but `Attach` ignores the
// answer and reads only `Next`, so no other part of `Limbo` is reached by this
// unit.
#ifndef CARGO_STUB_H
#define CARGO_STUB_H

#include <stddef.h>

class NoInitClass {
	public:
		NoInitClass(void) {}
};

class FootClass;
typedef FootClass ObjectClass;
typedef FootClass TechnoClass;

class FootClass {
	public:
		FootClass(void) : Next(0), LimboCalls(0), IsInLimbo(0) {}
		FootClass(NoInitClass const &) : Next(0), LimboCalls(0), IsInLimbo(0) {}

		bool Limbo(void) {
			LimboCalls++;
			IsInLimbo = 1;
			return(true);
		}

		ObjectClass * Next;
		int LimboCalls;
		unsigned char IsInLimbo;
};

#endif
