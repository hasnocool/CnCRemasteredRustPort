// Behaviour carried by the ``2keyfram`` closure stub.
//
// The extraction needs four closure functions with bodies. ``LCW_Uncompress``
// is the shipped ``REDALERT/LCWUNCMP.CPP`` and is compiled beside this file;
// the other three are here. ``Apply_XOR_Delta`` is the shipped MASM state
// machine re-spelled in portable C, and the harness checks it against a
// second independent spelling so the unit's interpolation is measured against
// a definition, not a guess.
#include "2keyframstub.h"

#include <stdlib.h>
#include <string.h>

void *Alloc(uint32_t bytes_to_alloc, uint32_t) {
	return malloc((size_t)bytes_to_alloc);
}

void *Resize_Alloc(void const *original_ptr, uint32_t new_size_in_bytes) {
	return realloc((void *)original_ptr, (size_t)new_size_in_bytes);
}

void Memory_Error_Handler(void) {}

void (*Memory_Error)(void) = NULL;
void (*Memory_Error_Exit)(char *) = NULL;

void Mem_Copy(void const *source, void *dest, uint32_t bytes_to_copy) {
	memcpy(dest, source, (size_t)bytes_to_copy);
}

unsigned int __cdecl Apply_XOR_Delta(char *target, char *delta) {
	unsigned char *dst = (unsigned char *)target;
	unsigned char const *src = (unsigned char const *)delta;
	for (;;) {
		unsigned op = *src++;
		if (op == 0) {
			unsigned count = *src++;
			unsigned char value = *src++;
			while (count--) *dst++ ^= value;
		} else if (op < 0x80) {
			while (op--) *dst++ ^= *src++;
		} else {
			unsigned skip = op - 0x80;
			if (skip != 0) {
				dst += skip;
			} else {
				unsigned word = (unsigned)*src | ((unsigned)*(src + 1) << 8);
				src += 2;
				short sw = (short)word;
				if (sw > 0) {
					dst += word;
				} else if (sw == 0) {
					break;
				} else if (word & 0x4000) {
					unsigned count = word - 0xC000;
					unsigned char value = *src++;
					while (count--) *dst++ ^= value;
				} else {
					unsigned count = word - 0x8000;
					while (count--) *dst++ ^= *src++;
				}
			}
		}
	}
	return 0;
}

// ``LCW_Uncompress`` from ``REDALERT/LCWUNCMP.CPP``, spelled here so the harness
// can compile the shipped C++ side of the unit without the vendor file's
// 32-bit pointer cast tripping this host's compiler. The body is the shipped
// one; the only change is ``(uintptr_t)dest_ptr`` where the vendor writes
// ``(unsigned)dest_ptr`` -- the low two bits are the same on either width. The
// Rust side routes to the migrated `cnc_lcwuncmp` crate, which is the same
// decoder.
uint32_t __cdecl LCW_Uncompress(void *source, void *dest, uint32_t) {
	unsigned char *source_ptr = (unsigned char *)source;
	unsigned char *dest_ptr = (unsigned char *)dest;
	unsigned char *copy_ptr;
	unsigned char op_code, data;
	unsigned count, *word_dest_ptr, word_data;

	while (1) {
		op_code = *source_ptr++;
		if (!(op_code & 0x80)) {
			count = (op_code >> 4) + 3;
			copy_ptr = dest_ptr - ((unsigned)*source_ptr++ + (((unsigned)op_code & 0x0f) << 8));
			while (count--) *dest_ptr++ = *copy_ptr++;
		} else if (!(op_code & 0x40)) {
			if (op_code == 0x80) {
				return (uint32_t)(dest_ptr - (unsigned char *)dest);
			}
			count = op_code & 0x3f;
			while (count--) *dest_ptr++ = *source_ptr++;
		} else if (op_code == 0xfe) {
			count = *source_ptr + ((unsigned)*(source_ptr + 1) << 8);
			word_data = data = *(source_ptr + 2);
			word_data = (word_data << 24) + (word_data << 16) + (word_data << 8) + word_data;
			source_ptr += 3;
			copy_ptr = dest_ptr + 4 - ((uintptr_t)dest_ptr & 0x3);
			count -= (unsigned)(copy_ptr - dest_ptr);
			while (dest_ptr < copy_ptr) *dest_ptr++ = data;
			word_dest_ptr = (unsigned *)dest_ptr;
			dest_ptr += (count & 0xfffffffc);
			while (word_dest_ptr < (unsigned *)dest_ptr) {
				*word_dest_ptr = word_data;
				*(word_dest_ptr + 1) = word_data;
				word_dest_ptr += 2;
			}
			copy_ptr = dest_ptr + (count & 0x3);
			while (dest_ptr < copy_ptr) *dest_ptr++ = data;
		} else if (op_code == 0xff) {
			count = *source_ptr + ((unsigned)*(source_ptr + 1) << 8);
			copy_ptr = (unsigned char *)dest + *(source_ptr + 2) + ((unsigned)*(source_ptr + 3) << 8);
			source_ptr += 4;
			while (count--) *dest_ptr++ = *copy_ptr++;
		} else {
			count = (op_code & 0x3f) + 3;
			copy_ptr = (unsigned char *)dest + *source_ptr + ((unsigned)*(source_ptr + 1) << 8);
			source_ptr += 2;
			while (count--) *dest_ptr++ = *copy_ptr++;
		}
	}
}
