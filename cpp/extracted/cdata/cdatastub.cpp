// The state behind `cdatastub.h` for the Red Alert template table.
#include "cdata.h"

/* `CONST.CPP:649-653`, the shipped theater suffixes. */
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE","TEMPERAT","TEM"},
	{"SNOW","SNOW","SNO"},
	{"INTERIOR","INTERIOR","INT"}
};

/* The deterministic all-clear icon/control maps (declared reduction: the
** shipped maps are asset data). */
static unsigned char const CDATA_MAP[13*8] = {0};
static unsigned char const CDATA_CONTROL[16] = {0};

unsigned char const * IconsetClass::Control_Map(void) const
{
	return CDATA_CONTROL;
}

unsigned char const * IconsetClass::Map_Data(void) const
{
	return CDATA_MAP;
}

TemplateHeap TemplateTypes;

TemplateTypeClass * TemplateHeap::Alloc(void)
{
	for (int index = 0; index < TEMPLATE_HEAP_CAPACITY; index++) {
		if (FreeFlag[index]) {
			FreeFlag[index] = false;
			TemplateTypeClass * pointer = (TemplateTypeClass *)
				(Storage + index * sizeof(TemplateTypeClass));
			ActivePointers[index] = pointer;
			ActiveCount++;
			return(pointer);
		}
	}
	return(NULL);
}

int TemplateHeap::Free(TemplateTypeClass * pointer)
{
	for (int index = 0; index < TEMPLATE_HEAP_CAPACITY; index++) {
		if (ActivePointers[index] == pointer) {
			FreeFlag[index] = true;
			ActivePointers[index] = NULL;
			ActiveCount--;
			return(1);
		}
	}
	return(0);
}

int CdataCreateCalls = 0;
int CdataCreateType[64];
int CdataCreateCell[64];

TemplateClass::TemplateClass(TemplateType type, CELL pos) :
	Type(type), Cell(pos)
{
	if (CdataCreateCalls < 64) {
		CdataCreateType[CdataCreateCalls] = (int)type;
		CdataCreateCell[CdataCreateCalls] = (int)pos;
	}
	CdataCreateCalls++;
}

/* `stricmp`'s shipped behaviour: ASCII case-insensitive compare. */
int stricmp(char const *a, char const *b)
{
	for (;;) {
		unsigned char ca = (unsigned char)*a++;
		unsigned char cb = (unsigned char)*b++;
		if (ca >= 'A' && ca <= 'Z') ca = (unsigned char)(ca + ('a' - 'A'));
		if (cb >= 'A' && cb <= 'Z') cb = (unsigned char)(cb + ('a' - 'A'));
		if (ca != cb) return (int)ca - (int)cb;
		if (ca == 0) return 0;
	}
}
