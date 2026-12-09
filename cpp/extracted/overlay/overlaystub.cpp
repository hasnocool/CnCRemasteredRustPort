// The out-of-unit state the overlay closure carries, plus the concrete pool
// storage. This TU is the harness's second source; it is not translated.
#include "overlay.h"

alignas(OverlayClass) static unsigned char OverlayPool[sizeof(OverlayClass) * OVERLAY_POOL_CAP];

OverlayHeapClass Overlays;
OverlayTypeHeapClass OverlayTypes;
MapClass Map;
BuildingHeapClass Buildings;
SessionClass Session;

bool GameActive = false;
int ScenarioInit = 0;
int NewINIFormat = 0;
char _staging_buffer[32000];

/* The shipped `delete this`: destructor, then the pool operator delete. */
void CNC_Overlay_Delete_This(OverlayClass * object)
{
	if (object) {
		object->~OverlayClass();
		OverlayClass::operator delete(object);
	}
}

extern "C" void CNC_OverlayCpp_Pool_Init(void)
{
	Overlays.Set_Heap(OverlayPool, OVERLAY_POOL_CAP, (int)sizeof(OverlayClass));
}

extern "C" void * CNC_OverlayCpp_Pool_Slot(int index)
{
	if (index < 0 || index >= OVERLAY_POOL_CAP) return (0);
	return ((void *)(OverlayPool + (size_t)index * sizeof(OverlayClass)));
}
