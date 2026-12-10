#include "ipxstub.h"
#include "ipx95.h"

static int initialise_result = 0;
static int initialise_calls = 0;

extern "C" BOOL IPX_Initialise(void)
{
	initialise_calls++;
	return (initialise_result);
}

extern "C" void CNC_IPX_Initialise_Set(int result)
{
	initialise_result = result;
}

extern "C" int CNC_IPX_Initialise_Calls(void)
{
	return (initialise_calls);
}

extern "C" void CNC_IPX_Initialise_Reset(void)
{
	initialise_result = 0;
	initialise_calls = 0;
}
