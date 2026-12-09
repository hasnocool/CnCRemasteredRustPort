// `JSHELL.H:207-210`'s bit primitives, in C.
//
// The shipped declarations are MSVC `#pragma aux` inline assembly over
// little-endian 32-bit words: bit `n` is word `n >> 5`, mask `1 << (n & 31)`.
// The scan helpers look for the first set (or clear) bit and return its index;
// past 4096 words they return -1, the shipped asm being unbounded.
#include "vectorstub.h"

void Set_Bit(void * array, int bit, int value)
{
	unsigned int *words = (unsigned int *)array;
	unsigned int mask = 1u << (bit & 31);
	if (value) {
		words[bit >> 5] |= mask;
	} else {
		words[bit >> 5] &= ~mask;
	}
}

int Get_Bit(void const * array, int bit)
{
	unsigned int const *words = (unsigned int const *)array;
	return (words[bit >> 5] >> (bit & 31)) & 1u;
}

static int First_Bit(unsigned int value)
{
	for (int bit = 0; bit < 32; bit++) {
		if (value & (1u << bit)) return bit;
	}
	return -1;
}

int First_True_Bit(void const * array)
{
	unsigned int const *words = (unsigned int const *)array;
	for (int word = 0; word < 4096; word++) {
		int bit = First_Bit(words[word]);
		if (bit != -1) return word * 32 + bit;
	}
	return -1;
}

int First_False_Bit(void const * array)
{
	unsigned int const *words = (unsigned int const *)array;
	for (int word = 0; word < 4096; word++) {
		int bit = First_Bit(~words[word]);
		if (bit != -1) return word * 32 + bit;
	}
	return -1;
}
