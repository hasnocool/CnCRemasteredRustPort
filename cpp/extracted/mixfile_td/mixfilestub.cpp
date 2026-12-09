// The one closure member that carries behaviour: `Calculate_CRC`.
//
// `TIBERIANDAWN/MiscAsm.cpp:1496` defines it as inline assembly. Reduced to C,
// the shipped routine is:
//
//   ebx = 0 (the accumulator)
//   ecx = length / 4 whole longwords:   for each, ebx = rol(ebx, 1) + longword
//   the remaining 0..3 bytes are packed little-endian into one longword (the
//   assembly's `ror eax, 8` per byte plus the closing shift), then the same
//   `rol/add` is applied once.
//
// The Red Alert `CRCEngine` (already migrated as `cnc_crc`) stages the same
// bytes the same way, so this is the TD spelling of the same hash -- but it is
// spelled here from the assembly rather than routed, because the TD source has
// no `CRCEngine` at all: its only definition is this assembly routine.
#include "mixfilestub.h"

int RequiredCD = -1;
bool RunningAsDLL = false;

extern "C" cnc_long Calculate_CRC(void const * buffer, cnc_long length)
{
	uint32_t crc = 0;
	unsigned char const * p = (unsigned char const *)buffer;
	cnc_long n = length;

	cnc_long words = n / 4;
	for (cnc_long i = 0; i < words; i++) {
		uint32_t word = (uint32_t)p[0]
			| ((uint32_t)p[1] << 8)
			| ((uint32_t)p[2] << 16)
			| ((uint32_t)p[3] << 24);
		crc = (crc << 1) | (crc >> 31);
		crc += word;
		p += 4;
	}

	cnc_long rest = n & 3;
	if (rest) {
		uint32_t word = 0;
		for (cnc_long i = 0; i < rest; i++) {
			word |= (uint32_t)p[i] << (8 * i);
		}
		crc = (crc << 1) | (crc >> 31);
		crc += word;
	}
	return (cnc_long)crc;
}
