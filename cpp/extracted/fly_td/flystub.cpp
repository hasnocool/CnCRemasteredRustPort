// The bodies of the two closure helpers `FLY.CPP`'s live code calls.
//
// `flystub.h` declares both; this translation unit defines them, which is the
// `door`/`doorstub.cpp` shape: a closure member carrying behaviour is a
// definition, and the stub is a second translation unit.
//
// 1. `Coord_Move` lives in `COORD.CPP`. That unit is already migrated as
//    `cnc_coord` -- including `calcx`/`calcy`, the shipped 16-bit instruction
//    sequence -- so the definition routes there. TD's `Move_Point` tables and
//    arithmetic were compared against the Red Alert extraction and are identical
//    modulo comments, so this is the same mover, spelled once.
//
// 2. `Fixed_To_Cardinal` lives in `MiscAsm.cpp`, and the shipped body is 32-bit
//    MSVC inline assembly:
//
//        mov  eax,[base]
//        mul  [fixed]          ; eax = (base * fixed) mod 2^32
//        add  eax,080h
//        test eax,0FF000000h
//        jnz  rneg1            ; if the high byte is set, return 0xFFFF
//        shr  eax,8
//        ...
//        rneg1: mov eax,0FFFFh
//
//    It is spelled statement for statement below. There is no shipped C body to
//    prove the spelling against, so both halves of the differential share it and
//    the deviation is recorded in the evidence -- the `facing_td` `ABS`
//    precedent.
#include "flystub.h"

// `cnc_coord`'s C ABI, the migrated `COORD.CPP`.
extern "C" long long cnc_coord_coord_move(long long start, int facing,
                                         unsigned short distance);

COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance)
{
	return (COORDINATE)cnc_coord_coord_move((long long)start, (int)facing, distance);
}

unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	unsigned product = base * fixed;		// mul [fixed], low 32 bits
	product += 0x80u;						// add eax,080h
	if (product & 0xFF000000u) {			// test eax,0FF000000h
		return 0xFFFFu;						// mov eax,0FFFFh
	}
	return product >> 8;					// shr eax,8
}
