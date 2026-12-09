// REDALERT/GETCPU.CPP, extracted without the unused standard-I/O include.
#include "getcpu.h"
#include <string.h>

void Get_CPU_Type(int & cpu_type, bool & mmx, char * vendor_id, int vendor_id_length)
{
	mmx = Detect_MMX_Availability();
	cpu_type = (int)CPUType;
	char * vendor_ptr = &VendorID[0];
	strncpy(vendor_id, vendor_ptr, vendor_id_length);
}
