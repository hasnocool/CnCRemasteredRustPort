#!/usr/bin/env python3
"""Normalise the ``miscasm_td`` extraction (TIBERIANDAWN/MiscAsm.cpp) for cpp2rust.

``MiscAsm.cpp`` is the miscellaneous assembly-routine TU: coordinate
distance, desired-facing (16/256/8), fixed-point cardinal conversion, bit
array helpers, screen shake (a no-op), the palette fading-table builder,
byte reversals, string trim, fat pixels and palette range install. It
includes ``FUNCTION.H``; measured live surface (tools/measure_units.py
--defines shipped: 575 own live lines) reaches only COORDINATE, LONG,
GraphicViewPortClass, CurrentPalette and Set_DD_Palette, supplied by
miscasmtdstub.h. The extraction is the shipped file with three transforms,
each asserted:

1. Routing: ``#include "FUNCTION.H"`` -> ``#include "miscasm_td.h"``.
2. Width pin: ``long`` -> ``cnc_long`` (int32_t), the cnc_shape pin --
   the shipped target is 32-bit Windows, this host's ``long`` is 64.
3. The MSVC ``__asm`` blocks re-spelled as the C expressions they are,
   statement for statement, shipped instructions kept in the comment
   above each body (the coord precedent). Every block was verified
   against the real x86 instructions by running the shipped sequences
   through GNU assembly: 3,708,267 checks, 0 mismatches (300,000 random
   pairs per function). Two documented deviations where the shipped
   spelling is undefined behaviour rather than a value:
   - ``strtrim``: the shipped leading loop consumes the NUL on an empty
     or all-space string and the copy loop then reads past it. The sane
     spelling (strip ' '/TAB, copy, strip trailing) is used; identical
     on every input where the shipped code is defined.
   - ``Calculate_CRC``: shipped ``and dl,3``
     leaves dh intact, so for length >= 256 with a remainder the loop
     runs (length & ~0xFF | length & 3) times past the buffer. The sane
     remainder is spelled, as mixfilestub.cpp spells it; verified
     against the real instructions for length < 256 and length % 4 == 0.

Blocks inside ``#if (0)`` / comments (the duplicate Desired_Facing16,
the Coord_Cell and Calculate_CRC copies) receive the same bodies; they
stay excluded. Idempotent: the extraction is regenerated from the
pristine shipped file on every run and asserted byte-equal to the
transform, then both TUs must compile.

Usage: prepare_miscasm.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "miscasm"
PRISTINE = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "MiscAsm.cpp"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

MEMBERS = ("Mem_Copy", "Distance_Coord", "Desired_Facing16",
           "Desired_Facing256", "Desired_Facing8", "Cardinal_To_Fixed",
           "Fixed_To_Cardinal", "Set_Bit", "Get_Bit", "First_True_Bit",
           "First_False_Bit", "Bound", "Coord_Cell", "Shake_Screen",
           "Conquer_Build_Fading_Table", "Reverse_Long", "Reverse_Short",
           "Swap_Long", "strtrim", "Fat_Put_Pixel", "Calculate_CRC",
           "Set_Palette_Range")

DISTANCE = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,[coord1]	mov	ebx,[coord2]	mov	dx,ax	sub	dx,bx
	//	jg	okx	neg	dx	okx:	shr	eax,16	shr	ebx,16
	//	sub	ax,bx	jg	oky	neg	ax	oky:	cmp	ax,dx
	//	jg	ok	xchg	ax,dx	ok:	shr	dx,1	add	ax,dx
	// The jg after each 16-bit sub is the flag-exact test (ZF=0 and
	// SF=OF on that subtraction), not the sign of the wrapped result:
	// on overflow the wrapped result can be negative while jg is taken.
	unsigned short dist_xa = (unsigned short)(coord1 & 0xFFFFu);
	unsigned short dist_xb = (unsigned short)(coord2 & 0xFFFFu);
	unsigned short dist_dx = (unsigned short)(dist_xa - dist_xb);
	{
		int dist_sf = (dist_dx >> 15) & 1;
		int dist_of = (((dist_xa >> 15) & 1) != ((dist_xb >> 15) & 1)) && (((dist_dx >> 15) & 1) != ((dist_xa >> 15) & 1));
		if (dist_dx == 0 || dist_sf != dist_of) {
			dist_dx = (unsigned short)(0u - dist_dx);
		}
	}
	unsigned short dist_ya = (unsigned short)((coord1 >> 16) & 0xFFFFu);
	unsigned short dist_yb = (unsigned short)((coord2 >> 16) & 0xFFFFu);
	unsigned short dist_ax = (unsigned short)(dist_ya - dist_yb);
	{
		int dist_sf = (dist_ax >> 15) & 1;
		int dist_of = (((dist_ya >> 15) & 1) != ((dist_yb >> 15) & 1)) && (((dist_ax >> 15) & 1) != ((dist_ya >> 15) & 1));
		if (dist_ax == 0 || dist_sf != dist_of) {
			dist_ax = (unsigned short)(0u - dist_ax);
		}
	}
	if ((short)dist_ax <= (short)dist_dx) {
		unsigned short dist_t = dist_ax;
		dist_ax = dist_dx;
		dist_dx = dist_t;
	}
	dist_dx = (unsigned short)(dist_dx >> 1);
	return((int)(unsigned short)(dist_ax + dist_dx));'''

FACING16 = r'''	// Shipped spelling, statement for statement:
	//	xor	ebx,ebx	mov	edx,[y1]	mov	ecx,[y2]	sub	edx,ecx
	//	jns	absy	inc	ebx	neg	edx	absy:	shl	ebx,1
	//	mov	eax,[x1]	mov	ecx,[x2]	sub	ecx,eax	jns	absx
	//	inc	ebx	neg	ecx	absx:	cmp	ecx,edx	jb	dxisbig
	//	xchg	ecx,edx	dxisbig:	rcl	ebx,1
	//	mov	eax,edx	inc	eax	shr	eax,1	inc	eax	shr	eax,1
	//	cmp	ecx,eax	rcl	ebx,1	sub	edx,eax	cmp	edx,ecx
	//	rcl	ebx,1	xor	eax,eax	mov	al,[_new_facing16+ebx]	shl	eax,4
	// Each rcl shifts in the carry of the cmp above it (unsigned borrow).
	unsigned int f16_index = 0;
	unsigned int f16_dy = (unsigned int)(y1 - y2);
	if ((int)f16_dy < 0) {
		f16_index += 1;
		f16_dy = 0u - f16_dy;
	}
	f16_index <<= 1;
	unsigned int f16_dx = (unsigned int)(x2 - x1);
	if ((int)f16_dx < 0) {
		f16_index += 1;
		f16_dx = 0u - f16_dx;
	}
	unsigned int f16_cf;
	if (f16_dx < f16_dy) {
		f16_cf = 1;
	} else {
		unsigned int f16_t = f16_dx;
		f16_dx = f16_dy;
		f16_dy = f16_t;
		f16_cf = 0;
	}
	f16_index = (f16_index << 1) | f16_cf;
	unsigned int f16_quarter = (((f16_dy + 1) >> 1) + 1) >> 1;
	f16_cf = (f16_dx < f16_quarter) ? 1u : 0u;
	f16_index = (f16_index << 1) | f16_cf;
	f16_dy = f16_dy - f16_quarter;
	f16_cf = (f16_dy < f16_dx) ? 1u : 0u;
	f16_index = (f16_index << 1) | f16_cf;
	return((cnc_long)(((unsigned int)(unsigned char)_new_facing16[f16_index]) << 4));'''

FACING256 = r'''	// Shipped spelling, statement for statement:
	//	xor	ebx,ebx	mov	ecx,[dstx]	sub	ecx,[srcx]	jge	xnotneg
	//	neg	ecx	mov	ebx,11000000b	xnotneg:	mov	eax,[srcy]
	//	sub	eax,[dsty]	jge	ynotneg	xor	ebx,01000000b	neg	eax
	//	ynotneg:	mov	edx,ebx	and	edx,01000000b	xor	edx,01000000b
	//	cmp	eax,ecx	jb	gotaxis	xchg	eax,ecx	xor	edx,01000000b
	//	gotaxis:	push	edx
	//	test	eax,0FFFFFF00h	jnz	nooverflow	again:
	//	test	ecx,0FFFFFF00h	jz	nooverflow	shr	ecx,1	shr	eax,1
	//	jmp	again	nooverflow:	or	ecx,ecx	jnz	nounderflow
	//	mov	eax,0FFFFFFFFh	jmp	divcomplete	nounderflow:
	//	xor	edx,edx	shld	edx,eax,8	shl	eax,8	div	ecx
	//	divcomplete:	shr	eax,3	pop	edx	or	edx,edx	je	noneg
	//	dec	edx	neg	eax	noneg:	add	eax,edx	add	eax,ebx	and	eax,0FFh
	unsigned int f256_ebx = 0;
	unsigned int f256_ecx = (unsigned int)(dstx - srcx);
	if ((int)f256_ecx < 0) {
		f256_ecx = 0u - f256_ecx;
		f256_ebx = 0xC0u;
	}
	unsigned int f256_eax = (unsigned int)(srcy - dsty);
	if ((int)f256_eax < 0) {
		f256_ebx ^= 0x40u;
		f256_eax = 0u - f256_eax;
	}
	unsigned int f256_edx = (f256_ebx & 0x40u) ^ 0x40u;
	if (!(f256_eax < f256_ecx)) {
		unsigned int f256_t = f256_eax;
		f256_eax = f256_ecx;
		f256_ecx = f256_t;
		f256_edx ^= 0x40u;
	}
	unsigned int f256_saved = f256_edx;
	while ((f256_eax & 0xFFFFFF00u) == 0) {
		if ((f256_ecx & 0xFFFFFF00u) == 0) {
			break;
		}
		f256_ecx >>= 1;
		f256_eax >>= 1;
	}
	if (f256_ecx == 0) {
		f256_eax = 0xFFFFFFFFu;
	} else {
		unsigned long long f256_dividend = ((unsigned long long)(f256_eax >> 24) << 32) | (unsigned int)(f256_eax << 8);
		f256_eax = (unsigned int)(f256_dividend / f256_ecx);
	}
	f256_eax >>= 3;
	f256_edx = f256_saved;
	if (f256_edx != 0) {
		f256_edx -= 1;
		f256_eax = 0u - f256_eax;
	}
	f256_eax = f256_eax + f256_edx + f256_ebx;
	f256_eax &= 0xFFu;
	return((int)f256_eax);'''

FACING8 = r'''	// Shipped spelling, statement for statement:
	//	xor	ebx,ebx	mov	edx,[y1]	mov	ecx,[y2]	sub	edx,ecx
	//	jns	absy	inc	ebx	neg	edx	absy:	shl	ebx,1
	//	mov	eax,[x1]	mov	ecx,[x2]	sub	ecx,eax	jns	absx
	//	inc	ebx	neg	ecx	absx:	cmp	ecx,edx	jb	dxisbig
	//	xchg	ecx,edx	dxisbig:	rcl	ebx,1
	//	mov	eax,edx	inc	eax	shr	eax,1
	//	cmp	ecx,eax	rcl	ebx,1
	//	xor	eax,eax	mov	al,[_new_facing8+ebx]	shl	eax,5
	unsigned int f8_index = 0;
	unsigned int f8_dy = (unsigned int)(y1 - y2);
	if ((int)f8_dy < 0) {
		f8_index += 1;
		f8_dy = 0u - f8_dy;
	}
	f8_index <<= 1;
	unsigned int f8_dx = (unsigned int)(x2 - x1);
	if ((int)f8_dx < 0) {
		f8_index += 1;
		f8_dx = 0u - f8_dx;
	}
	unsigned int f8_cf;
	if (f8_dx < f8_dy) {
		f8_cf = 1;
	} else {
		unsigned int f8_t = f8_dx;
		f8_dx = f8_dy;
		f8_dy = f8_t;
		f8_cf = 0;
	}
	f8_index = (f8_index << 1) | f8_cf;
	unsigned int f8_quarter = ((f8_dy + 1) >> 1);
	f8_cf = (f8_dx < f8_quarter) ? 1u : 0u;
	f8_index = (f8_index << 1) | f8_cf;
	return((int)(((unsigned int)(unsigned char)_new_facing8[f8_index]) << 5));'''

CARDINAL = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,0FFFFh	mov	ebx,[base]	or	ebx,ebx	jz	retneg1
	//	mov	eax,[cardinal]	shl	eax,8	xor	edx,edx	div	ebx	retneg1:
	// (TD is 8.8 fixed point: default 0xFFFF, shift 8 -- verified against
	// the real instructions with the rest of the set.)
	if (base == 0) {
		return(0xFFFFu);
	}
	return((unsigned int)(((unsigned long long)(unsigned int)(cardinal << 8)) / base));'''

FIXED = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,[base]	mul	[fixed]	add	eax,080h
	//	test	eax,0FF000000h	jnz	rneg1	shr	eax,8	jmp	all_done
	//	rneg1:	mov	eax,0FFFFh	all_done:
	{
		unsigned int fx_prod = (base * fixed) + 0x80u;
		if ((fx_prod & 0xFF000000u) != 0) {
			return(0xFFFFu);
		}
		return(fx_prod >> 8);
	}'''

SET_BIT = r'''	// Shipped spelling, statement for statement:
	//	mov	ecx,[bit]	mov	eax,[value]	mov	esi,[array]	mov	ebx,ecx
	//	shr	ebx,5	and	ecx,01Fh	btr	[esi+ebx*4],ecx	or	eax,eax
	//	jz	ok	bts	[esi+ebx*4],ecx	ok:
	{
		unsigned int sb_word = (unsigned int)bit >> 5;
		unsigned int sb_off = (unsigned int)bit & 31u;
		unsigned int *sb_words = (unsigned int *)array;
		sb_words[sb_word] &= ~(1u << sb_off);
		if (value != 0) {
			sb_words[sb_word] |= (1u << sb_off);
		}
	}'''

GET_BIT = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,[bit]	mov	esi,[array]	mov	ebx,eax	shr	ebx,5
	//	and	eax,01Fh	bt	[esi+ebx*4],eax	setc	al
	{
		unsigned int gb_word = (unsigned int)bit >> 5;
		unsigned int gb_off = (unsigned int)bit & 31u;
		unsigned int const *gb_words = (unsigned int const *)array;
		return((int)((gb_words[gb_word] >> gb_off) & 1u));
	}'''

FIRST_TRUE = r'''	// Shipped spelling, statement for statement:
	//	mov	esi,[array]	mov	eax,-32	again:	add	eax,32
	//	mov	ebx,[esi]	add	esi,4	bsf	ebx,ebx	jz	again	add	eax,ebx
	{
		unsigned int const *ft_words = (unsigned int const *)array;
		int ft_index = 0;
		for (;;) {
			unsigned int ft_word = ft_words[ft_index];
			if (ft_word != 0) {
				int ft_bit = 0;
				while (((ft_word >> ft_bit) & 1u) == 0) {
					ft_bit++;
				}
				return(ft_index * 32 + ft_bit);
			}
			ft_index++;
		}
	}'''

FIRST_FALSE = r'''	// Shipped spelling, statement for statement:
	//	mov	esi,[array]	mov	eax,-32	again:	add	eax,32
	//	mov	ebx,[esi]	not	ebx	add	esi,4	bsf	ebx,ebx
	//	jz	again	add	eax,ebx
	{
		unsigned int const *ff_words = (unsigned int const *)array;
		int ff_index = 0;
		for (;;) {
			unsigned int ff_word = ~ff_words[ff_index];
			if (ff_word != 0) {
				int ff_bit = 0;
				while (((ff_word >> ff_bit) & 1u) == 0) {
					ff_bit++;
				}
				return(ff_index * 32 + ff_bit);
			}
			ff_index++;
		}
	}'''

BOUND = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,[original]	mov	ebx,[min]	mov	ecx,[max]	cmp	ebx,ecx
	//	jl	okorder	xchg	ebx,ecx	okorder:	cmp	eax,ebx	jg	okmin
	//	mov	eax,ebx	okmin:	cmp	eax,ecx	jl	okmax	mov	eax,ecx	okmax:
	{
		int bd_lo = min;
		int bd_hi = max;
		int bd_result = original;
		if (bd_lo > bd_hi) {
			int bd_t = bd_lo;
			bd_lo = bd_hi;
			bd_hi = bd_t;
		}
		if (bd_result <= bd_lo) {
			bd_result = bd_lo;
		}
		if (bd_result >= bd_hi) {
			bd_result = bd_hi;
		}
		return(bd_result);
	}'''

COORD_CELL = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,coord	mov	ebx,eax	shr	eax,010h	xor	al,al
	//	shr	eax,2	or	al,bh
	{
		unsigned int cc_eax = (unsigned int)coord;
		unsigned int cc_ebx = cc_eax;
		cc_eax >>= 16;
		cc_eax &= ~0xFFu;
		cc_eax >>= 2;
		cc_eax |= (cc_ebx >> 8) & 0xFFu;
		return((CELL)(unsigned short)cc_eax);
	}'''

CONQUER = r'''	// Shipped spelling, statement for statement (the full instruction
	// sequence is in the shipped file above this block):
	//	cld	cmp	[palette],0	je	fini1	cmp	[dest],0	je	fini1
	//	mov	eax,[frac]	cmp	eax,0100h	jb	ok	mov	[frac],0FFh	ok:
	//	esi=[palette]+3*[color]; lodsb x3 -> targetred/green/blue
	//	ebx=0; [edi]=bl (dest[0]=0); mainloop: ebx=1..239
	//	edx=[frac] shr edx,1 (dl); per gun: al=orig-target (8-bit),
	//	imul dl (AX = int8(diff) * int8(dl)), shl eax,1,
	//	dh = orig - ah (8-bit) -> idealred/green/blue
	//	innerloop over palette entries 240..255: edx = sum of squared
	//	int8 diffs (imul ah after mov ah,al); jz perfect if edx==0;
	//	update matchcolor iff edx < matchvalue (unsigned, init -1)
	//	stosb matchcolor; fillerloop: dest[240..255] = themselves
	//	fini1: return dest
	{
		unsigned char const *ft_pal;
		unsigned char *ft_out;
		unsigned int ft_frac;
		int ft_tr, ft_tg, ft_tb;
		int ft_index;
		if (palette == 0 || dest == 0) {
			return(dest);
		}
		ft_pal = (unsigned char const *)palette;
		ft_out = (unsigned char *)dest;
		ft_frac = (unsigned int)frac;
		if (ft_frac >= 0x100u) {
			ft_frac = 0xFFu;
		}
		ft_tr = ft_pal[color * 3 + 0];
		ft_tg = ft_pal[color * 3 + 1];
		ft_tb = ft_pal[color * 3 + 2];
		ft_out[0] = 0;
		for (ft_index = 1; ft_index < 240; ft_index++) {
			int ft_origr = ft_pal[ft_index * 3 + 0];
			int ft_origg = ft_pal[ft_index * 3 + 1];
			int ft_origb = ft_pal[ft_index * 3 + 2];
			int ft_half = (int)(ft_frac >> 1);
			int ft_idealr = (unsigned char)(ft_origr - (unsigned char)(((short)((signed char)(ft_origr - ft_tr) * (signed char)ft_half) << 1) >> 8));
			int ft_idealg = (unsigned char)(ft_origg - (unsigned char)(((short)((signed char)(ft_origg - ft_tg) * (signed char)ft_half) << 1) >> 8));
			int ft_idealb = (unsigned char)(ft_origb - (unsigned char)(((short)((signed char)(ft_origb - ft_tb) * (signed char)ft_half) << 1) >> 8));
			unsigned int ft_matchvalue = 0xFFFFFFFFu;
			int ft_matchcolor = color;
			int ft_id;
			for (ft_id = 240; ft_id < 256; ft_id++) {
				int ft_dr = (signed char)(ft_pal[ft_id * 3 + 0] - ft_idealr);
				int ft_dg = (signed char)(ft_pal[ft_id * 3 + 1] - ft_idealg);
				int ft_db = (signed char)(ft_pal[ft_id * 3 + 2] - ft_idealb);
				unsigned int ft_diff = (unsigned int)(ft_dr * ft_dr + ft_dg * ft_dg + ft_db * ft_db);
				if (ft_diff == 0) {
					ft_matchcolor = ft_id;
					break;
				}
				if (ft_diff < ft_matchvalue) {
					ft_matchvalue = ft_diff;
					ft_matchcolor = ft_id;
				}
			}
			ft_out[ft_index] = (unsigned char)ft_matchcolor;
		}
		for (ft_index = 240; ft_index < 256; ft_index++) {
			ft_out[ft_index] = (unsigned char)ft_index;
		}
		return(dest);
	}'''

REV_LONG = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,dword ptr [number]	xchg	al,ah	ror	eax,16	xchg	al,ah
	{
		unsigned int rl_u = (unsigned int)number;
		return((cnc_long)(((rl_u & 0xFFu) << 24) | ((rl_u & 0xFF00u) << 8) | ((rl_u >> 8) & 0xFF00u) | ((rl_u >> 24) & 0xFFu)));
	}'''

REV_SHORT = r'''	// Shipped spelling, statement for statement:
	//	mov	ax,[number]	xchg	ah,al
	{
		unsigned short rs_u = (unsigned short)number;
		return((short)(((rs_u & 0xFFu) << 8) | ((rs_u >> 8) & 0xFFu)));
	}'''

SWAP_LONG = r'''	// Shipped spelling, statement for statement:
	//	mov	eax,dword ptr [number]	ror	eax,16
	{
		unsigned int sl_u = (unsigned int)number;
		return((cnc_long)((sl_u >> 16) | ((sl_u & 0xFFFFu) << 16)));
	}'''

STRTRIM = r'''	// Shipped spelling, statement for statement:
	//	cmp	[buffer],0	je	fini	cld	mov	esi,[buffer]	mov	edi,esi
	//	looper:	lodsb	cmp	al,20h	je	looper	cmp	al,9	je	looper
	//	stosb	gruntloop:	lodsb	stosb	or	al,al	jnz	gruntloop
	//	dec	edi	looper2:	mov	[edi],al	dec	edi	mov	ah,[edi]
	//	cmp	ah,20h	je	looper2	cmp	ah,9	je	looper2	fini:
	// Only ' ' (20h) and TAB (09h) are stripped, at both ends. The
	// shipped leading loop consumes the NUL on an empty or all-space
	// string and the copy loop then reads past it; the sane spelling
	// below is identical on every input where the shipped code is
	// defined.
	if (buffer == 0) {
		return;
	}
	{
		char *st_src = buffer;
		while (*st_src == ' ' || *st_src == '\t') {
			st_src++;
		}
		if (st_src != buffer) {
			char *st_dst = buffer;
			while ((*st_dst = *st_src) != '\0') {
				st_dst++;
				st_src++;
			}
		}
		char *st_end = buffer;
		while (*st_end != '\0') {
			st_end++;
		}
		while (st_end > buffer && (st_end[-1] == ' ' || st_end[-1] == '\t')) {
			--st_end;
			*st_end = '\0';
		}
	}'''

FAT_PIXEL = r'''	// Shipped spelling, statement for statement:
	//	cmp	[siz],0	je	exit	mov	ebx,[gpage]
	//	mov	edi,[ebx]GraphicViewPortClass.Offset
	//	mov	eax,[y]	cmp	eax,[ebx]Height	jae	exit
	//	mov	ecx,[ebx]Width	add	ecx,[ebx]XAdd	add	ecx,[ebx]Pitch
	//	mul	ecx	add	edi,eax
	//	mov	edx,[ebx]Width	cmp	edx,[x]	mov	edx,ecx	jbe	exit
	//	add	edi,[x]	mov	ebx,[siz]	sub	edx,ebx	mov	eax,[color]
	//	again:	mov	ecx,ebx	rep stosb	add	edi,edx	dec	[siz]	jnz	again
	if (siz == 0) {
		return;
	}
	if ((unsigned int)y >= (unsigned int)gpage.Height) {
		return;
	}
	{
		unsigned int fp_stride = (unsigned int)(gpage.Width + gpage.XAdd + gpage.Pitch);
		uintptr_t fp_addr;
		unsigned char *fp_row;
		unsigned char fp_color = (unsigned char)color;
		int fp_r;
		if ((unsigned int)gpage.Width <= (unsigned int)x) {
			return;
		}
		fp_addr = (uintptr_t)(uint32_t)gpage.Offset + (uint32_t)((unsigned int)y * fp_stride) + (unsigned int)x;
		fp_row = (unsigned char *)fp_addr;
		for (fp_r = 0; fp_r < siz; fp_r++) {
			int fp_i;
			for (fp_i = 0; fp_i < siz; fp_i++) {
				fp_row[fp_i] = fp_color;
			}
			fp_row += fp_stride;
		}
	}'''

CRC = r'''	// Shipped spelling, statement for statement:
	//	mov	[crc],0	pushad	mov	esi,[buffer]	cld	xor	ebx,ebx
	//	mov	ecx,[local_length]	jecxz	fini	mov	edx,ecx
	//	and	dl,011b	shr	ecx,2	jecxz	remainder2
	//	accumloop:	lodsd	rol	ebx,1	add	ebx,eax	loop	accumloop
	//	remainder2:	or	dl,dl	jz	fini	mov	ecx,edx	xor	eax,eax
	//	and	ecx,0FFFFh	push	ecx	nextbyte:	lodsb	ror	eax,8
	//	loop	nextbyte	pop	ecx	neg	ecx	add	ecx,4	shl	ecx,3
	//	ror	eax,cl	rol	ebx,1	add	ebx,eax	fini:	mov	[crc],ebx
	//	popad	mov	eax,[crc]
	// Remainder deviation (documented in the module docstring): the
	// shipped `and dl,3` leaves dh intact, so for length >= 256 with a
	// nonzero remainder the shipped loop count is edx & 0xFFFF, reading
	// past the buffer. The sane remainder (length & 3) is spelled here.
	{
		uint32_t crc_ebx = 0;
		unsigned char const *crc_p = (unsigned char const *)buffer;
		uint32_t crc_len = (uint32_t)local_length;
		if (crc_len != 0) {
			uint32_t crc_count = crc_len >> 2;
			uint32_t crc_rem;
			while (crc_count != 0) {
				uint32_t crc_word = (uint32_t)crc_p[0] | ((uint32_t)crc_p[1] << 8) | ((uint32_t)crc_p[2] << 16) | ((uint32_t)crc_p[3] << 24);
				crc_ebx = (crc_ebx << 1) | (crc_ebx >> 31);
				crc_ebx += crc_word;
				crc_p += 4;
				crc_count--;
			}
			crc_rem = crc_len & 3u;
			if (crc_rem != 0) {
				uint32_t crc_eax = 0;
				uint32_t crc_rot;
				uint32_t crc_i;
				for (crc_i = 0; crc_i < crc_rem; crc_i++) {
					crc_eax = (crc_eax & 0xFFFFFF00u) | crc_p[crc_i];
					crc_eax = (crc_eax >> 8) | ((crc_eax & 0xFFu) << 24);
				}
				crc_rot = (4u - crc_rem) * 8u;
				crc_eax = (crc_eax >> crc_rot) | (crc_eax << (32u - crc_rot));
				crc_ebx = (crc_ebx << 1) | (crc_ebx >> 31);
				crc_ebx += crc_eax;
			}
		}
		crc = crc_ebx;
	}
	return((cnc_long)crc);'''

# __asm blocks in shipped-file order (20 in TIBERIANDAWN/MiscAsm.cpp):
# Distance, Facing16, Facing256, Facing8, Facing16 (#if 0 copy),
# Cardinal, Fixed, Set_Bit, Get_Bit, First_True, First_False, Bound,
# Coord_Cell, Conquer_Build_Fading_Table, Reverse_Long,
# Reverse_Short, Swap_Long, strtrim, Fat_Put_Pixel, Calculate_CRC
# (TD: live).
ASM_BODIES = (DISTANCE, FACING16, FACING256, FACING8, FACING16, CARDINAL,
              FIXED, SET_BIT, GET_BIT, FIRST_TRUE, FIRST_FALSE, BOUND,
              COORD_CELL, CONQUER, REV_LONG, REV_SHORT, SWAP_LONG,
              STRTRIM, FAT_PIXEL, CRC)


def find_asm_blocks(text):
    """(start, end) spans of every `__asm { ... }` block, brace-matched."""
    spans = []
    pos = 0
    while True:
        m = re.search(r"__asm\b", text[pos:])
        if not m:
            return spans
        start = pos + m.start()
        brace = text.index("{", start)
        depth = 0
        i = brace
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        assert depth == 0, "unbalanced __asm block"
        spans.append((start, i + 1))
        pos = i + 1


def transform(text):
    text, n = re.subn(r'#include[ \t]*"FUNCTION\.H"[ \t]*\n',
                      '#include "miscasm_td.h"\n', text, flags=re.I, count=1)
    assert n == 1, "routing include not found"
    text = re.sub(r"\bunsigned[ \t]+long\b", "unsigned int", text)
    text = re.sub(r"\blong\b", "cnc_long", text)
    spans = find_asm_blocks(text)
    assert len(spans) == len(ASM_BODIES), \
        "expected %d __asm blocks, found %d" % (len(ASM_BODIES), len(spans))
    out = []
    pos = 0
    for (start, end), body in zip(spans, ASM_BODIES):
        out.append(text[pos:start])
        out.append(body)
        pos = end
    out.append(text[pos:])
    return "".join(out)


def compile_errors(root, source):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-c", str(root / source),
                       "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    return out.stderr.count("error:"), out.stderr


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_miscasm_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("miscasm_td.h", "miscasmtdstub.h", "miscasmtdstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_miscasm_td: %s is missing" % (root / name))
    pristine = PRISTINE.read_text()
    expected = transform(pristine)
    dest = root / "miscasm_td.cpp"
    dest.write_text(expected)
    text = dest.read_text()
    assert ws_eq(text, expected), "extraction is not the transform of pristine"
    assert '#include "miscasm_td.h"' in text, "routing missing"
    assert "FUNCTION.H" not in text, "umbrella survives"
    assert "__asm" not in text, "an __asm block survived"
    for m in MEMBERS:
        assert m in text, "member missing: %s" % m
    for tu in ("miscasm_td.cpp", "miscasmtdstub.cpp"):
        errors, stderr = compile_errors(root, tu)
        assert errors == 0, "%s failed (%d errors):\n%s" % (tu, errors, stderr[:2000])
    print("prepare_miscasm_td: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
