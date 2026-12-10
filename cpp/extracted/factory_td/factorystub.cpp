// The definitions the `factory` closure needs, and only those.
//
// `factorystub.h` declares them; the module's own source and the differential
// harness both link against this file, so the shipped class's reads of
// `Frame`, `GameActive` and `ScenarioInit`, and its calls into the `Factories`
// pool, have one definition on the C++ side. The Rust side carries the
// equivalent state in `rust/cnc_factory_td/src/lib.rs`.
#include "factory.h"

/* `JSHELL.H`'s process-wide frame counter. */
int Frame = 0;

/* `EXTERNS.H:313` (defined by `GLOBALS.CPP:495`). */
bool GameActive = false;

/* `EXTERNS.H:315`: the scenario-init guard Abandon brackets its delete with. */
int ScenarioInit = 0;

/* `EXTERNS.H:74` (defined by `GLOBALS.CPP:58`). */
bool Debug_Instant_Build = false;

FactoryPoolClass Factories;

namespace {

/* The fixed pool's slots: raw storage only -- FactoryClass objects are
** placement-constructed by the caller (the shipped operator new contract),
** never by the pool. */
const int FACTORY_POOL_SLOTS = 32; /* FACTORY_MAX, DEFINES.H:1940 */

alignas(8) unsigned char FactoryStorage[FACTORY_POOL_SLOTS][sizeof(FactoryClass)];
bool FactorySlotUsed[FACTORY_POOL_SLOTS];

int Slot_Index(FactoryClass const * ptr)
{
	if (ptr == NULL) {
		return(-1);
	}
	unsigned char const * raw = (unsigned char const *)ptr;
	for (int i = 0; i < FACTORY_POOL_SLOTS; i++) {
		if (raw == FactoryStorage[i]) {
			return(i);
		}
	}
	return(-1);
}

} // namespace

/* `HEAP.CPP`'s FixedIHeapClass::ID: the 1-based slot index, 0 off-pool. */
int FactoryPoolClass::ID(FactoryClass const * ptr) const
{
	int slot = Slot_Index(ptr);
	return(slot < 0 ? 0 : slot + 1);
}

void * FactoryPoolClass::Allocate(void)
{
	AllocateCalls++;
	for (int i = 0; i < FACTORY_POOL_SLOTS; i++) {
		if (!FactorySlotUsed[i]) {
			FactorySlotUsed[i] = true;
			return((void *)FactoryStorage[i]);
		}
	}
	return(NULL);
}

int FactoryPoolClass::Free_All(void)
{
	FreeAllCalls++;
	int freed = 0;
	for (int i = 0; i < FACTORY_POOL_SLOTS; i++) {
		if (FactorySlotUsed[i]) {
			FactorySlotUsed[i] = false;
			freed++;
		}
	}
	return(freed);
}

void FactoryPoolClass::Free(FactoryClass * ptr)
{
	FreeCalls++;
	int slot = Slot_Index(ptr);
	if (slot >= 0) {
		FactorySlotUsed[slot] = false;
	}
}
