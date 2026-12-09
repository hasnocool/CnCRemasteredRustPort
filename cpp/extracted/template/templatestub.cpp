// The out-of-unit state the template closure carries, plus the concrete pool
// storage. This TU is the harness's second source; it is not translated.
#include "template.h"

alignas(TemplateClass) static unsigned char TemplatePool[sizeof(TemplateClass) * TEMPLATE_POOL_CAP];

TemplateHeapClass Templates;
TemplateTypeHeapClass TemplateTypes;
MapClass Map;

bool GameActive = false;
int ScenarioInit = 0;
TheaterType LastTheater = THEATER_TEMPERATE;

/* The game's `Init_Heap` shape: hand the concrete heap its backing store.
** `TemplateClass` is complete here, so the slot size is the shipped `sizeof`. */
/* The shipped `delete this`: destructor, then the pool operator delete. */
void CNC_Template_Delete_This(TemplateClass * object)
{
	if (object) {
		object->~TemplateClass();
		TemplateClass::operator delete(object);
	}
}

extern "C" void CNC_TemplateCpp_Pool_Init(void)
{
	Templates.Set_Heap(TemplatePool, TEMPLATE_POOL_CAP, (int)sizeof(TemplateClass));
}

extern "C" void * CNC_TemplateCpp_Pool_Slot(int index)
{
	if (index < 0 || index >= TEMPLATE_POOL_CAP) return (0);
	return ((void *)(TemplatePool + (size_t)index * sizeof(TemplateClass)));
}
