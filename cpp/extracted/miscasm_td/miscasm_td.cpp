//
// Copyright 2020 Electronic Arts Inc.
//
// TiberianDawn.DLL and RedAlert.dll and corresponding source code is free 
// software: you can redistribute it and/or modify it under the terms of 
// the GNU General Public License as published by the Free Software Foundation, 
// either version 3 of the License, or (at your option) any later version.

// TiberianDawn.DLL and RedAlert.dll and corresponding source code is distributed 
// in the hope that it will be useful, but with permitted additional restrictions 
// under Section 7 of the GPL. See the GNU General Public License in LICENSE.TXT 
// distributed with this program. You should have received a copy of the 
// GNU General Public License along with permitted additional restrictions 
// with this program. If not, see https://github.com/electronicarts/CnC_Remastered_Collection


/*
** 
**   Misc. assembly code moved from headers
** 
** 
** 
** 
** 
*/

#include "miscasm_td.h"



extern "C" void __cdecl Mem_Copy(void const *source, void *dest, unsigned int bytes_to_copy)
{
	memcpy(dest, source, bytes_to_copy);
}			  


/***********************************************************************************************
 * Distance -- Determines the lepton distance between two coordinates.                         *
 *                                                                                             *
 *    This routine is used to determine the distance between two coordinates. It uses the      *
 *    Dragon Strike method of distance determination and thus it is very fast.                 *
 *                                                                                             *
 * INPUT:   coord1   -- First coordinate.                                                      *
 *                                                                                             *
 *          coord2   -- Second coordinate.                                                     *
 *                                                                                             *
 * OUTPUT:  Returns the lepton distance between the two coordinates.                           *
 *                                                                                             *
 * WARNINGS:   none                                                                            *
 *                                                                                             *
 * HISTORY:                                                                                    *
 *   05/27/1994 JLB : Created.                                                                 *
 *=============================================================================================*/
int Distance_Coord(COORDINATE coord1, COORDINATE coord2)
{
		// Shipped spelling, statement for statement:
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
	return((int)(unsigned short)(dist_ax + dist_dx));
}			  




/*
;***************************************************************************
;* DESIRED_FACING16 -- Converts coordinates into a facing number.          *
;*                                                                         *
;*      This converts coordinates into a desired facing number that ranges *
;*      from 0 to 15 (0 equals North and going clockwise).                 *
;*                                                                         *
;* INPUT:       x1,y1   -- Position of origin point.                       *
;*                                                                         *
;*              x2,y2   -- Position of target.                             *
;*                                                                         *
;* OUTPUT:      Returns desired facing as a number from 0 to 255 but       *
;*              accurate to 22.5 degree increments.                        *
;*                                                                         *
;* WARNINGS:    If the two coordinates are the same, then -1 will be       *
;*              returned.  It is up to you to handle this case.            *
;*                                                                         *
;* HISTORY:                                                                *
;*   08/14/1991 JLB : Created.                                             *
;*=========================================================================*
*/

cnc_long __cdecl Desired_Facing16(cnc_long x1, cnc_long y1, cnc_long x2, cnc_long y2)
{
	static const char _new_facing16[] = {
		3, 2, 4,-1, 1, 2,0,-1,
		13,14,12,-1,15,14,0,-1,
		5, 6, 4,-1, 7, 6,8,-1,
		11,10,12,-1, 9,10,8,-1
	};

	
		// Shipped spelling, statement for statement:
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
	return((cnc_long)(((unsigned int)(unsigned char)_new_facing16[f16_index]) << 4));
}















/*
;***************************************************************************
;* Desired_Facing256 -- Desired facing algorithm 0..255 resolution.        *
;*                                                                         *
;*    This is a desired facing algorithm that has a resolution of 0        *
;*    through 255.                                                         *
;*                                                                         *
;* INPUT:   srcx,srcy   -- Source coordinate.                              *
;*                                                                         *
;*          dstx,dsty   -- Destination coordinate.                         *
;*                                                                         *
;* OUTPUT:  Returns with the desired facing to face the destination        *
;*          coordinate from the position of the source coordinate.  North  *
;*          is 0, East is 64, etc.                                         *
;*                                                                         *
;* WARNINGS:   This routine is slower than the other forms of desired      *
;*             facing calculation.  Use this routine when accuracy is      *
;*             required.                                                   *
;*                                                                         *
;* HISTORY:                                                                *
;*   12/24/1991 JLB : Adapted.                                             *
;*=========================================================================*/

int __cdecl Desired_Facing256(LONG srcx, LONG srcy, LONG dstx, LONG dsty)
{
	
		// Shipped spelling, statement for statement:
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
	return((int)f256_eax);
}		 












/*

;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Support Library                          *
;*                                                                         *
;*                    File Name : FACING8.ASM                              *
;*                                                                         *
;*                   Programmer : Joe L. Bostic                            *
;*                                                                         *
;*                   Start Date : May 8, 1991                              *
;*                                                                         *
;*                  Last Update : February 6, 1995  [BWG]                  *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   Desired_Facing8 -- Determines facing to reach a position.             *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *


IDEAL
P386
MODEL USE32 FLAT

GLOBAL	 C Desired_Facing8	:NEAR
;	INCLUDE	"wwlib.i"

	DATASEG

; 8 direction desired facing lookup table.  Build the index according
; to the following bits:
;
; bit 3 = Is y2 < y1?
; bit 2 = Is x2 < x1?
; bit 1 = Is the ABS(x2-x1) < ABS(y2-y1)?
; bit 0 = Is the facing closer to a major axis?
//NewFacing8	DB	1,2,1,0,7,6,7,0,3,2,3,4,5,6,5,4

//	CODESEG
*/

/*
;***************************************************************************
;* DESIRED_FACING8 -- Determines facing to reach a position.               *
;*                                                                         *
;*    This routine will return with the most desirable facing to reach     *
;*    one position from another.  It is accurate to a resolution of 0 to   *
;*    7.                                                                   *
;*                                                                         *
;* INPUT:       x1,y1   -- Position of origin point.                       *
;*                                                                         *
;*              x2,y2   -- Position of target.                             *
;*                                                                         *
;* OUTPUT:      Returns desired facing as a number from 0..255 with an     *
;*              accuracy of 32 degree increments.                          *
;*                                                                         *
;* WARNINGS:    If the two coordinates are the same, then -1 will be       *
;*              returned.  It is up to you to handle this case.            *
;*                                                                         *
;* HISTORY:                                                                *
;*   07/15/1991 JLB : Documented.                                          *
;*   08/08/1991 JLB : Same position check.                                 *
;*   08/14/1991 JLB : New algorithm                                        *
;*   02/06/1995 BWG : Convert to 32-bit                                    *
;*=========================================================================*
*/
int __cdecl Desired_Facing8(cnc_long x1, cnc_long y1, cnc_long x2, cnc_long y2)
{
	
	static const char _new_facing8[] = {1,2,1,0,7,6,7,0,3,2,3,4,5,6,5,4};
	
		// Shipped spelling, statement for statement:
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
	return((int)(((unsigned int)(unsigned char)_new_facing8[f8_index]) << 5));
	
}



#if (0)

/*
	; $Header: //depot/Projects/Mobius/QA/Project/Run/SOURCECODE/TIBERIANDAWN/MiscAsm.cpp#139 $
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Support Library                          *
;*                                                                         *
;*                    File Name : FACING16.ASM                             *
;*                                                                         *
;*                   Programmer : Joe L. Bostic                            *
;*                                                                         *
;*                   Start Date : May 8, 1991                              *
;*                                                                         *
;*                  Last Update : February 6, 1995  [BWG]                  *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   Desired_Facing16 -- Converts coordinates into a facing number.        *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *


IDEAL
P386
MODEL USE32 FLAT

GLOBAL	 C Desired_Facing16	:NEAR
;	INCLUDE	"wwlib.i"

	DATASEG

; 16 direction desired facing lookup table.  Build the index according
; to the following bits:
;
; bit 4 = Is y2 < y1?
; bit 3 = Is x2 < x1?
; bit 2 = Is the ABS(x2-x1) < ABS(y2-y1)?
; bit 1 = Is the lesser absolute difference very close to zero?
; bit 0 = Is the lesser absolute difference very close to the greater dist?
NewFacing16	DB	 3, 2, 4,-1, 1, 2,0,-1
		DB	13,14,12,-1,15,14,0,-1
		DB	 5, 6, 4,-1, 7, 6,8,-1
		DB	11,10,12,-1, 9,10,8,-1

	CODESEG

;***************************************************************************
;* DESIRED_FACING16 -- Converts coordinates into a facing number.          *
;*                                                                         *
;*      This converts coordinates into a desired facing number that ranges *
;*      from 0 to 15 (0 equals North and going clockwise).                 *
;*                                                                         *
;* INPUT:       x1,y1   -- Position of origin point.                       *
;*                                                                         *
;*              x2,y2   -- Position of target.                             *
;*                                                                         *
;* OUTPUT:      Returns desired facing as a number from 0 to 255 but       *
;*              accurate to 22.5 degree increments.                        *
;*                                                                         *
;* WARNINGS:    If the two coordinates are the same, then -1 will be       *
;*              returned.  It is up to you to handle this case.            *
;*                                                                         *
;* HISTORY:                                                                *
;*   08/14/1991 JLB : Created.                                             *
;*=========================================================================*
*/
cnc_long __cdecl Desired_Facing16(cnc_long x1, cnc_long y1, cnc_long x2, cnc_long y2)
{
	
		// Shipped spelling, statement for statement:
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
	return((cnc_long)(((unsigned int)(unsigned char)_new_facing16[f16_index]) << 4));
}
		
	
			  
	
#if (0)
	PROC	Desired_Facing16 C near
	USES	ebx, ecx, edx

	ARG	x1:DWORD
	ARG	y1:DWORD
	ARG	x2:DWORD
	ARG	y2:DWORD

	xor	ebx,ebx			; Index byte (built).

	; Determine Y axis difference.
	mov	edx,[y1]
	mov	ecx,[y2]
	sub	edx,ecx			; DX = Y axis (signed).
	jns	short ??absy
	inc	ebx			; Set the signed bit.
	neg	edx			; ABS(y)
??absy:

	; Determine X axis difference.
	shl	ebx,1
	mov	eax,[x1]
	mov	ecx,[x2]
	sub	ecx,eax			; CX = X axis (signed).
	jns	short ??absx
	inc	ebx			; Set the signed bit.
	neg	ecx			; ABS(x)
??absx:

	; Determine the greater axis.
	cmp	ecx,edx
	jb	short ??dxisbig
	xchg	ecx,edx
??dxisbig:
	rcl	ebx,1			; Y > X flag bit.

	; Determine the closeness or farness of lesser axis.
	mov	eax,edx
	inc	eax			; Round up.
	shr	eax,1
	inc	eax			; Round up.
	shr	eax,1			; 1/4 of greater axis.

	cmp	ecx,eax
	rcl	ebx,1			; Very close to major axis bit.

	sub	edx,eax
	cmp	edx,ecx
	rcl	ebx,1			; Very far from major axis bit.

	xor	eax,eax
	mov	al,[NewFacing16+ebx]

	; Normalize to 0..FF range.
	shl	eax,4

	ret

	ENDP	Desired_Facing16

	END
#endif
#endif
















/*
;***********************************************************************************************
;* Cardinal_To_Fixed -- Converts cardinal numbers into a fixed point number.                   *
;*                                                                                             *
;*    This utility function will convert cardinal numbers into a fixed point fraction. The     *
;*    use of fixed point numbers occurs throughout the product -- since it is a convenient     *
;*    tool. The fixed point number is based on the formula:                                    *
;*                                                                                             *
;*       result = cardinal / base                                                              *
;*                                                                                             *
;*    The accuracy of the fixed point number is limited to 1/256 as the lowest and up to       *
;*    256 as the largest.                                                                      *
;*                                                                                             *
;* INPUT:   base     -- The key number to base the fraction about.                             *
;*                                                                                             *
;*          cardinal -- The other number (hey -- what do you call it?)                         *
;*                                                                                             *
;* OUTPUT:  Returns with the fixed point number of the "cardinal" parameter as it relates      *
;*          to the "base" parameter.                                                           *
;*                                                                                             *
;* WARNINGS:   none                                                                            *
;*                                                                                             *
;* HISTORY:                                                                                    *
;*   02/17/1995 BWG : Created.                                                                 *
;*=============================================================================================*/

unsigned int __cdecl Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
		// Shipped spelling, statement for statement:
	//	mov	eax,0FFFFh	mov	ebx,[base]	or	ebx,ebx	jz	retneg1
	//	mov	eax,[cardinal]	shl	eax,8	xor	edx,edx	div	ebx	retneg1:
	// (TD is 8.8 fixed point: default 0xFFFF, shift 8 -- verified against
	// the real instructions with the rest of the set.)
	if (base == 0) {
		return(0xFFFFu);
	}
	return((unsigned int)(((unsigned long long)(unsigned int)(cardinal << 8)) / base));	
}

#if (0)
	PROC	Cardinal_To_Fixed C near
	USES	ebx, edx

	ARG	base:DWORD
	ARG	cardinal:DWORD

	mov	eax,0FFFFh		; establish default return value

	mov	ebx,[base]
	or	ebx,ebx
	jz	near ??retneg1		; if base==0, return 65535

	mov	eax,[cardinal]		; otherwise, return (cardinal*256)/base
	shl	eax,8
	xor	edx,edx
	div	ebx

??retneg1:
	ret

	ENDP	Cardinal_To_Fixed
#endif

/*
;***********************************************************************************************
;* Fixed_To_Cardinal -- Converts a fixed point number into a cardinal number.                  *
;*                                                                                             *
;*    Use this routine to convert a fixed point number into a cardinal number.                 *
;*                                                                                             *
;* INPUT:   base     -- The base number that the original fixed point number was created from. *
;*                                                                                             *
;*          fixed    -- The fixed point number to convert.                                     *
;*                                                                                             *
;* OUTPUT:  Returns with the reconverted number.                                               *
;*                                                                                             *
;* WARNINGS:   none                                                                            *
;*                                                                                             *
;* HISTORY:                                                                                    *
;*   02/17/1995 BWG : Created.                                                                 *
;*=============================================================================================*/

unsigned int __cdecl Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
//	PROC	Fixed_To_Cardinal C near
//	USES	edx

//	ARG	base:DWORD
//	ARG	fixed:DWORD

		// Shipped spelling, statement for statement:
	//	mov	eax,[base]	mul	[fixed]	add	eax,080h
	//	test	eax,0FF000000h	jnz	rneg1	shr	eax,8	jmp	all_done
	//	rneg1:	mov	eax,0FFFFh	all_done:
	{
		unsigned int fx_prod = (base * fixed) + 0x80u;
		if ((fx_prod & 0xFF000000u) != 0) {
			return(0xFFFFu);
		}
		return(fx_prod >> 8);
	}


#if (0)
	mov	eax,[base]
	mul	[fixed]
	add	eax,080h		; eax = (base * fixed) + 0x80

	test	eax,0FF000000h		; if high byte set, return FFFF
	jnz	??rneg1
	shr	eax,8			; else, return eax/256
	ret
??rneg1	:
	mov	eax,0FFFFh		; establish default return value
	ret

	ENDP	Fixed_To_Cardinal

	END
#endif


}















void __cdecl Set_Bit(void * array, int bit, int value)
{
		// Shipped spelling, statement for statement:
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
	}
}


int __cdecl Get_Bit(void const * array, int bit)
{
		// Shipped spelling, statement for statement:
	//	mov	eax,[bit]	mov	esi,[array]	mov	ebx,eax	shr	ebx,5
	//	and	eax,01Fh	bt	[esi+ebx*4],eax	setc	al
	{
		unsigned int gb_word = (unsigned int)bit >> 5;
		unsigned int gb_off = (unsigned int)bit & 31u;
		unsigned int const *gb_words = (unsigned int const *)array;
		return((int)((gb_words[gb_word] >> gb_off) & 1u));
	}
}

int __cdecl First_True_Bit(void const * array)
{
		// Shipped spelling, statement for statement:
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
	}
}


int __cdecl First_False_Bit(void const * array)
{
		// Shipped spelling, statement for statement:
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
	}
}

int __cdecl Bound(int original, int min, int max)
{		
		// Shipped spelling, statement for statement:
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
	}
}









CELL __cdecl Coord_Cell(COORDINATE coord)
{
		// Shipped spelling, statement for statement:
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
	}

}









/*
;***********************************************************
; SHAKE_SCREEN
;
; VOID Shake_Screen(int shakes);
;
; This routine shakes the screen the number of times indicated.
;
; Bounds Checking: None
;
;*
*/ 
void __cdecl Shake_Screen(int shakes)
{
	// PG_TO_FIX	
	// Need a different solution for shaking the screen
	shakes;
}



#if (0)
GLOBAL	C Shake_Screen	:NEAR

	CODESEG

;***********************************************************
; SHAKE_SCREEN
;
; VOID Shake_Screen(int shakes);
;
; This routine shakes the screen the number of times indicated.
;
; Bounds Checking: None
;
;*
	PROC	Shake_Screen C near
	USES	ecx, edx

	ARG	shakes:DWORD
 ret

	mov	ecx,[shakes]

;;; push es
;;; mov ax,40h
;;; mov es,ax
;;; mov dx,[es:63h]
;;; pop es
	mov	eax,[0463h]		; get CRTC I/O port
	mov	dx,ax
	add	dl,6			; video status port

??top_loop:

??start_retrace:
	in	al,dx
	test	al,8
	jz	??start_retrace

??end_retrace:
	in	al,dx
	test	al,8
	jnz	??end_retrace

	cli
	sub	dl,6			; dx = 3B4H or 3D4H

	mov	ah,01			; top word of start address
	mov	al,0Ch
	out	dx,al
	xchg	ah,al
	inc	dx
	out	dx,al
	xchg	ah,al
	dec	dx

	mov	ah,040h			; bottom word = 40 (140h)
	inc	al
	out	dx,al
	xchg	ah,al
	inc	dx
	out	dx,al
	xchg	ah,al

	sti
	add	dl,5

??start_retrace2:
	in	al,dx
	test	al,8
	jz	??start_retrace2

??end_retrace2:
	in	al,dx
	test	al,8
	jnz	??end_retrace2

??start_retrace3:
	in	al,dx
	test	al,8
	jz	??start_retrace3

??end_retrace3:
	in	al,dx
	test	al,8
	jnz	??end_retrace3

	cli
	sub	dl,6			; dx = 3B4H or 3D4H

	mov	ah,0
	mov	al,0Ch
	out	dx,al
	xchg	ah,al
	inc	dx
	out	dx,al
	xchg	ah,al
	dec	dx

	mov	ah,0
	inc	al
	out	dx,al
	xchg	ah,al
	inc	dx
	out	dx,al
	xchg	ah,al

	sti
	add	dl,5

	loop	??top_loop

	ret

	ENDP	Shake_Screen

;***********************************************************

	END

#endif














/*

;***************************************************************************
;* Conquer_Build_Fading_Table -- Builds custom shadow/light fading table.  *
;*                                                                         *
;*    This routine is used to build a special fading table for C&C.  There *
;*    are certain colors that get faded to and cannot be faded again.      *
;*    With this rule, it is possible to draw a shadow multiple times and   *
;*    not have it get any lighter or darker.                               *
;*                                                                         *
;* INPUT:   palette  -- Pointer to the 768 byte IBM palette to build from. *
;*                                                                         *
;*          dest     -- Pointer to the 256 byte remap table.               *
;*                                                                         *
;*          color    -- Color index of the color to "fade to".             *
;*                                                                         *
;*          frac     -- The fraction to fade to the specified color        *
;*                                                                         *
;* OUTPUT:  Returns with pointer to the remap table.                       *
;*                                                                         *
;* WARNINGS:   none                                                        *
;*                                                                         *
;* HISTORY:                                                                *
;*   10/07/1992 JLB : Created.                                             *
;*=========================================================================*/

void * __cdecl Conquer_Build_Fading_Table(void const *palette, void *dest, int color, int frac)
{	
	/*
	global C	Conquer_Build_Fading_Table : NEAR
	PROC	Conquer_Build_Fading_Table C near
	USES	ebx, ecx, edi, esi

	ARG	palette:DWORD
	ARG	dest:DWORD
	ARG	color:DWORD
	ARG	frac:DWORD

	LOCAL	matchvalue:DWORD	; Last recorded match value.
	LOCAL	targetred:BYTE		; Target gun red.
	LOCAL	targetgreen:BYTE	; Target gun green.
	LOCAL	targetblue:BYTE		; Target gun blue.
	LOCAL	idealred:BYTE
	LOCAL	idealgreen:BYTE
	LOCAL	idealblue:BYTE
	LOCAL	matchcolor:BYTE		; Tentative match color.
	
ALLOWED_COUNT	EQU	16
ALLOWED_START	EQU	256-ALLOWED_COUNT
	*/

#define	ALLOWED_COUNT	16
#define	ALLOWED_START	256-ALLOWED_COUNT

	int matchvalue = 0;	//:DWORD	; Last recorded match value.
	unsigned char targetred = 0;		//BYTE		; Target gun red.
	unsigned char targetgreen = 0;	//BYTE		; Target gun green.
	unsigned char targetblue = 0;		//BYTE		; Target gun blue.
	unsigned char idealred = 0;		//BYTE	
	unsigned char idealgreen = 0;		//BYTE	
	unsigned char idealblue = 0;		//BYTE	
	unsigned char matchcolor = 0;		//:BYTE		; Tentative match color.

		// Shipped spelling, statement for statement (the full instruction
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
	}
}






extern "C" cnc_long __cdecl Reverse_Long(cnc_long number)
{
		// Shipped spelling, statement for statement:
	//	mov	eax,dword ptr [number]	xchg	al,ah	ror	eax,16	xchg	al,ah
	{
		unsigned int rl_u = (unsigned int)number;
		return((cnc_long)(((rl_u & 0xFFu) << 24) | ((rl_u & 0xFF00u) << 8) | ((rl_u >> 8) & 0xFF00u) | ((rl_u >> 24) & 0xFFu)));
	}
}


extern "C" short __cdecl Reverse_Short(short number)
{
		// Shipped spelling, statement for statement:
	//	mov	ax,[number]	xchg	ah,al
	{
		unsigned short rs_u = (unsigned short)number;
		return((short)(((rs_u & 0xFFu) << 8) | ((rs_u >> 8) & 0xFFu)));
	}
}	



extern "C" cnc_long __cdecl Swap_Long(cnc_long number)
{
		// Shipped spelling, statement for statement:
	//	mov	eax,dword ptr [number]	ror	eax,16
	{
		unsigned int sl_u = (unsigned int)number;
		return((cnc_long)((sl_u >> 16) | ((sl_u & 0xFFFFu) << 16)));
	}
}








/*



;***************************************************************************
;* strtrim -- Remove the trailing white space from a string.               *
;*                                                                         *
;*    Use this routine to remove white space characters from the beginning *
;*    and end of the string.        The string is modified in place by     *
;*    this routine.                                                        *
;*                                                                         *
;* INPUT:   buffer   -- Pointer to the string to modify.                   *
;*                                                                         *
;* OUTPUT:     none                                                        *
;*                                                                         *
;* WARNINGS:   none                                                        *
;*                                                                         *
;* HISTORY:                                                                *
;*   10/07/1992 JLB : Created.                                             *
;*=========================================================================*
; VOID cdecl strtrim(BYTE *buffer);
	global C	strtrim :NEAR
	PROC	strtrim C near
	USES	ax, edi, esi

	ARG	buffer:DWORD		; Pointer to string to modify.
*/
void __cdecl strtrim(char *buffer)
{
		// Shipped spelling, statement for statement:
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
	}
}


/*
;***************************************************************************
;* Fat_Put_Pixel -- Draws a fat pixel.                                     *
;*                                                                         *
;*    Use this routine to draw a "pixel" that is bigger than 1 pixel       *
;*    across.  This routine is faster than drawing a similar small shape   *
;*    and faster than calling Fill_Rect.                                   *
;*                                                                         *
;* INPUT:   x,y       -- Screen coordinates to draw the pixel's upper      *
;*                       left corner.                                      *
;*                                                                         *
;*          color     -- The color to render the pixel in.                 *
;*                                                                         *
;*          size      -- The number of pixels width of the big "pixel".    *
;*                                                                         *
;*          page      -- The pointer to a GraphicBuffer class or something *
;*                                                                         *
;* OUTPUT:  none                                                           *
;*                                                                         *
;* WARNINGS:   none                                                        *
;*                                                                         *
;* HISTORY:                                                                *
;*   03/17/1994 JLB : Created.                                             *
;*=========================================================================*
; VOID cdecl Fat_Put_Pixel(cnc_long x, cnc_long y, cnc_long color, cnc_long size, void *page)
	global C	Fat_Put_Pixel:NEAR
	PROC	Fat_Put_Pixel C near
	USES	eax, ebx, ecx, edx, edi, esi

	ARG	x:DWORD		; X coordinate of upper left pixel corner.
	ARG	y:DWORD		; Y coordinate of upper left pixel corner.
	ARG	color:DWORD	; Color to use for the "pixel".
	ARG	siz:DWORD	; Size of "pixel" to plot (square).
	ARG	gpage:DWORD	; graphic page address to plot onto
*/

void __cdecl Fat_Put_Pixel(int x, int y, int color, int siz, GraphicViewPortClass &gpage)
{
		// Shipped spelling, statement for statement:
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
	}
}











/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood Library                         *
;*                                                                         *
;*                    File Name : CRC.ASM                                  *
;*                                                                         *
;*                   Programmer : Joe L. Bostic                            *
;*                                                                         *
;*                   Start Date : June 12, 1992                            *
;*                                                                         *
;*                  Last Update : February 10, 1995 [BWG]                  *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

GLOBAL	C Calculate_CRC	:NEAR

	CODESEG
*/

extern "C" cnc_long __cdecl Calculate_CRC(void *buffer, cnc_long length)
{
	unsigned int crc;

	unsigned int local_length = (unsigned int) length;

		// Shipped spelling, statement for statement:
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
	return((cnc_long)crc);
}






extern "C" void __cdecl Set_Palette_Range(void *palette)
{
	if (palette == NULL) {
		return;
	}

	memcpy(CurrentPalette, palette, 768);
	Set_DD_Palette(palette);
}