// GETCPU.CPP's public entry point and its measured assembly closure.
#ifndef GETCPU_H
#define GETCPU_H

#include "getcpustub.h"

void Get_CPU_Type(int & cpu_type, bool & mmx, char * vendor_id, int vendor_id_length);

#endif
