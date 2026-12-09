// The out-of-unit state the smudge closure carries, plus the concrete pool
// storage. This TU is the harness's C++ half; the Rust half defines the same
// globals and the same hook in `rust/cnc_smudge/src/lib.rs` / the generated
// translation, and both halves compile the same `smudgestub.h`.
#include "smudge.h"

/* `GLOBALS.CPP:91`'s smudge-type heap. Its records are filled lazily by
** `Smudge_Type_Pool_Init` on the first `Ptr`, which both halves call through
** the translated `Ptr`. */
SmudgeTypeHeapClass SmudgeTypes;

/* `GLOBALS.CPP`'s overlay heap, flattened to the one singleton reduction. */
OverlayTypeClass OverlayTypeRef;

/* The base accessor's default (declared reduction). */
ObjectTypeClass ObjectTypeRef;

/* `GLOBALS.CPP`'s smudge object pool. `GLOBALS.CPP:129` binds
** `CCPtr<SmudgeTypeClass>::Heap` to `SmudgeTypes`; the CCPtr wrapper is
** flattened to the pointer, so there is no heap binding here. */
SmudgeHeapClass Smudges;

MapClass Map;

bool GameActive = false;

char * SmudgeStrtokState = NULL;

/* The pool's backing store, the shipped static heap. */
alignas(SmudgeClass) static unsigned char SmudgePool[sizeof(SmudgeClass) * SMUDGE_POOL_CAP];

/* The shipped `delete this`: the destructor's reached body (`if (GameActive)
** Limbo(); Class = 0;`), then the pool operator delete. The two steps are
** spelled explicitly rather than by calling `object->~SmudgeClass()`: an
** explicit call to a virtual destructor is not required to run the dynamic
** type's body, and measured at -O2 clang left `Class = 0` out of the inline
** path -- the object's own destructor is the same two steps. */
void CNC_Smudge_Delete_This(SmudgeClass * object)
{
	if (object != NULL) {
		if (GameActive) {
			object->ObjectClass::Limbo();
		}
		object->Class = NULL;
		SmudgeClass::operator delete(object);
	}
}

/* The harness's `Init_Heap` shape: hand the concrete heap its backing store. */
extern "C" void CNC_SmudgeCpp_Pool_Init(void)
{
	Smudges.Set_Heap(SmudgePool, SMUDGE_POOL_CAP, (int)sizeof(SmudgeClass));
}
