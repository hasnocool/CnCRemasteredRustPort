// The closure `RAND.CPP` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/RAND.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the live functions reach **nothing** from the
// umbrella and exactly one name -- `Fixed_To_Cardinal`, whose shipped body is
// `JSHELL.H`'s `#pragma aux`. `Sim_Random` is a table walk and needs nothing at
// all; `Sim_IRandom` is the one call site. The Red Alert copy includes
// `COORDA.h` for the same name; this tree declares it in `JSHELL.H` only.
//
// The `#pragma aux` is the six-instruction sequence recorded as the K5 wall:
//
//     mul	edx			; EDX:EAX = EAX * EDX, unsigned
//     add	eax,080h		; round up by half a fixed unit
//     test	eax,0FF000000h		; any bit above the low 24 set?
//     jz	ok
//     mov	eax,000FFFFFFh		; overflow: clamp to 0xFFFF after the shift
//     ok:
//     shr	eax,8			; fixed -> cardinal
//
// Every step is a 32-bit unsigned operation, so the whole thing is a pure
// integer expression, re-spelled here statement for statement. Two details are
// not obvious from reading it:
//
//   * `mul edx` keeps only the **low 32 bits** of the 64-bit product, so a
//     product that overflows the 32-bit register is truncated first and only
//     then rounded -- `Fixed_To_Cardinal(0x10000, 0x10000)` is `0`, not a
//     clamp.
//   * the overflow test runs **after** the `+0x80`, and clamps to
//     `0x00FFFFFF`, which the trailing `shr 8` turns into exactly `0xFFFF`.
//
// This is the same routine Red Alert's `COORDA.ASM` carries; the harness runs
// the shipped instructions through GNU inline assembly and compares both sides.
#ifndef RANDSTUB_H
#define RANDSTUB_H

/* `COORDA.ASM` / `JSHELL.H`'s `Fixed_To_Cardinal`, statement for statement:
** the low half of the 32-bit product, `+ 0x80`, `0xFFFF` when `test
** eax,0FF000000h` is non-zero, else `>> 8`. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	unsigned product = base * fixed;	/* `mul edx`: low 32 bits only */
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return (product >> 8);
}

#endif
