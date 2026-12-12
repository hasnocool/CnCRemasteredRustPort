#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Recorder definitions for the `sidebarglyphx` closure -- see the header.
//
// Translated with the unit (rules pattern): the Rust half runs this same
// file, so factory/house/techno/event behaviour cannot drift between sides.
#include "sidebarglyphx_td.h"

bool Debug_Map = false;
bool ScenarioInit = false;

static int SpeakCount = 0;
static int SpeakLast = -1;
static int ManualPlaceCount = 0;

static TechnoTypeClass StubTech;
static int StubTechPresent = 0;
static int StubTechCanBuild = 0;

static FactoryClass StubFactory;
static int StubFactoryPresent = 0;
static int StubHackPrevented = 0;
static BuildingClass StubBuilder;
static int StubBuilderPresent = 0;

static FactoryClass FactoryPool[64];
static SidebarGlyphxClass *StubContext = 0;

static RemapControlType StubScheme = { 7 };

static unsigned char StubIOBuffer[16384];
static int StubIOLen = 0;
static int StubPipePutCount = 0;
static int StubPipeLastLen = 0;
static int StubStrawGetCount = 0;
static int StubStrawLastLen = 0;

void const * ObjectTypeClass::PipShapes = (void const *)(cnc_ulong)0x9110000;

FactoryListClass Factories;
EventListClass OutList;

void Speak(VoxType vox)
{
	SpeakLast = (int)vox;
	SpeakCount++;
}

RemapControlType * ControlClass::Get_Color_Scheme(void)
{
	return(&StubScheme);
}

int Straw::Get(void * buf, int len)
{
	int n = len;
	StubStrawGetCount++;
	StubStrawLastLen = len;
	if (n > StubIOLen) {
		n = StubIOLen;
	}
	if (n > 0 && buf) {
		memcpy(buf, StubIOBuffer, (size_t)n);
	}
	return(n);
}

void Pipe::Put(void const * buf, int len)
{
	int n = len;
	StubPipePutCount++;
	StubPipeLastLen = len;
	if (n > (int)sizeof(StubIOBuffer)) {
		n = (int)sizeof(StubIOBuffer);
	}
	if (n > 0 && buf) {
		memcpy(StubIOBuffer, buf, (size_t)n);
	}
	StubIOLen = n;
}


bool Read_Object(void *ptr, int class_size, FileClass & file, bool has_vtable)
{
	(void)file; (void)has_vtable;
	StubStrawGetCount++;
	StubStrawLastLen = class_size;
	int n = class_size;
	if (n > StubIOLen) {
		n = StubIOLen;
	}
	if (n > 0 && ptr) {
		memcpy(ptr, StubIOBuffer, (size_t)n);
	}
	return(n == class_size);
}

bool Write_Object(void *ptr, int class_size, FileClass & file)
{
	(void)file;
	StubPipePutCount++;
	StubPipeLastLen = class_size;
	int n = class_size;
	if (n > (int)sizeof(StubIOBuffer)) {
		n = (int)sizeof(StubIOBuffer);
	}
	if (n > 0 && ptr) {
		memcpy(StubIOBuffer, ptr, (size_t)n);
	}
	StubIOLen = n;
	return(true);
}

TechnoClass * FactoryClass::Get_Object(void)
{
	if (ObjectRTTI < 0) {
		return(0);
	}
	Obj.Type = (RTTIType)ObjectRTTI;
	return(&Obj);
}

void FactoryClass::Abandon(void)
{
	AbandonCount++;
}

BuildingClass * TechnoClass::Who_Can_Build_Me(bool a, bool b)
{
	(void)a;
	(void)b;
	if (StubBuilderPresent) {
		return(&StubBuilder);
	}
	return(0);
}

FactoryClass * FactoryListClass::Raw_Ptr(int id)
{
	if (id < 0 || id >= 64) {
		return(0);
	}
	return(&FactoryPool[id]);
}

void * TechnoTypeClass::Who_Can_Build_Me(bool a, bool b, HousesType house) const
{
	(void)a;
	(void)b;
	(void)house;
	if (StubTechCanBuild) {
		return((void *)&StubTech);
	}
	return(0);
}

TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)
{
	(void)type;
	(void)id;
	if (StubTechPresent) {
		return(&StubTech);
	}
	return(0);
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	static HouseClass houses[16];
	static HouseTypeStub types[16];
	static int init[16];
	int idx = (int)house;
	if (idx < 0 || idx >= 16) {
		return(0);
	}
	if (!init[idx]) {
		types[idx].House = house;
		houses[idx].Class = &types[idx];
		init[idx] = 1;
	}
	return(&houses[idx]);
}

void * HouseClass::Remap_Table(bool a, int remap)
{
	(void)a;
	return((void *)(cnc_ulong)(0x10000 + remap));
}

FactoryClass * HouseClass::Fetch_Factory(RTTIType type)
{
	(void)type;
	if (StubFactoryPresent) {
		return(&StubFactory);
	}
	return(0);
}

bool HouseClass::Is_Hack_Prevented(RTTIType type, int id)
{
	(void)type;
	(void)id;
	return(StubHackPrevented != 0);
}

void HouseClass::Manual_Place(BuildingClass * builder, BuildingClass * pending)
{
	(void)builder;
	(void)pending;
	ManualPlaceCount++;
}

void EventListClass::Add(EventClass const & ev)
{
	Last = ev;
	Count++;
}

SidebarGlyphxClass * Get_Current_Context_Sidebar(HouseClass * player_ptr)
{
	(void)player_ptr;
	return(StubContext);
}

void Stub_Set_Tech_Present(int present) { StubTechPresent = present; }
void Stub_Set_Tech_Can_Build(int can) { StubTechCanBuild = can; }
void Stub_Set_Tech_Remap(int remap) { StubTech.Remap = remap; }
void Stub_Set_Tech_Cost(int cost) { StubTech.Cost = cost; }
void Stub_Set_Tech_Cameo(void const * cameo) { StubTech.CameoData = cameo; }
void Stub_Set_Factory_Present(int present) { StubFactoryPresent = present; }
void Stub_Set_Hack_Prevented(int prevented) { StubHackPrevented = prevented; }
void Stub_Set_Builder_Present(int present) { StubBuilderPresent = present; }
void Stub_Set_Context_Sidebar(SidebarGlyphxClass * sidebar) { StubContext = sidebar; }

void Stub_Reset_Recorders(void)
{
	SpeakCount = 0;
	SpeakLast = -1;
	ManualPlaceCount = 0;
	StubFactoryPresent = 0;
	StubHackPrevented = 0;
	StubBuilderPresent = 0;
	StubTechPresent = 0;
	StubTechCanBuild = 0;
	StubContext = 0;
	StubIOLen = 0;
	StubPipePutCount = 0;
	StubPipeLastLen = 0;
	StubStrawGetCount = 0;
	StubStrawLastLen = 0;
	OutList.Count = 0;
	OutList.Last = EventClass();
	for (int i = 0; i < 64; i++) {
		FactoryPool[i] = FactoryClass();
	}
	StubFactory = FactoryClass();
}

int Stub_Speak_Count(void) { return(SpeakCount); }
int Stub_Speak_Last(void) { return(SpeakLast); }
int Stub_Event_Count(void) { return(OutList.Count); }
int Stub_Event_Last_Type(void) { return(OutList.Last.Type); }
int Stub_Event_Last_ID(void) { return(OutList.Last.ID); }
int Stub_Event_Last_Param(void) { return(OutList.Last.Param); }
int Stub_Manual_Place_Count(void) { return(ManualPlaceCount); }
int Stub_Pipe_Put_Count(void) { return(StubPipePutCount); }
int Stub_Pipe_Last_Len(void) { return(StubPipeLastLen); }
int Stub_Straw_Get_Count(void) { return(StubStrawGetCount); }
int Stub_Straw_Last_Len(void) { return(StubStrawLastLen); }
