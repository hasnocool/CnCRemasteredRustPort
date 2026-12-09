// UDPADDR.CPP's public entry point. The shipped unit is a single function whose
// live body is `return false;`; everything below the `#if (0)` in the source is
// compiled out. The measured closure is empty -- no class, no global, no called
// function -- so the stub carries only the declaration set the header needs.
#ifndef UDPADDR_H
#define UDPADDR_H

#include "udpaddrstub.h"

bool Get_Broadcast_Addresses(void);

#endif
