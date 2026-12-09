// The closure `cargo.cpp` needs from the object model.
//
// `TIBERIANDAWN/CARGO.CPP` is 39 own live lines -- `Attach`, `Detach_Object` and
// `Attached_Object` -- and includes `function.h`, the umbrella that pulls in the
// whole object model. Its live lines reach exactly two names through it:
//
//   * `ObjectClass::Next`, the intrusive singly linked list pointer. `Attach`
//     walks a passed object's chain to its tail and splices the old hold behind
//     it; `Detach_Object` unlinks the head. The pointer is `ObjectClass *` in
//     the shipped tree and every object in the chain is a `FootClass`.
//   * `FootClass`, the transported object. `Attach` calls `Limbo` on it once,
//     before it is linked into the hold.
//
// Both are de-virtualized and narrowed to what the unit reaches. `Limbo`'s
// shipped body lives in `FOOT.CPP` (it unlinks the object from the map), outside
// this unit; the stub records the call instead, and the differential harness
// compares that record on both sides. `Id` gives a node an identity the harness
// can serialise, since a pointer address is not comparable across the two
// implementations.
#ifndef CARGO_STUB_H
#define CARGO_STUB_H

#include <stddef.h>

class ObjectClass {
	public:
		ObjectClass * Next;
};

class FootClass : public ObjectClass {
	public:
		void Limbo() { LimboCalls++; }

		int Id;
		int LimboCalls;
};

#endif
