// The heap's out-of-line members, used by the C++ side of the harness.
//
// `CCPtr` itself only calls `Length()` and `operator[]`; `Set`/`Reset` are the
// harness's fill and clear, giving the same slot table on both sides.
#include "ccptrstub.h"

FixedIHeapClass::FixedIHeapClass(void) : Count(0)
{
	for (int i = 0; i < 64; i++) {
		Slots[i] = NULL;
	}
}

FixedIHeapClass::~FixedIHeapClass(void)
{
}

int FixedIHeapClass::Length(void) const
{
	return Count;
}

void * FixedIHeapClass::operator [] (int index) const
{
	return Slots[index];
}

void FixedIHeapClass::Set(int index, void * object)
{
	if (index < 0 || index >= 64) return;
	Slots[index] = object;
	if (Count < index + 1) Count = index + 1;
}

void FixedIHeapClass::Reset(void)
{
	Count = 0;
	for (int i = 0; i < 64; i++) {
		Slots[i] = NULL;
	}
}
