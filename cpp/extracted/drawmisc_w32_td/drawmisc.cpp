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
** 
**  Misc asm functions from ww lib
**  ST - 12/19/2018 1:20PM
** 
** 
** 
** 
** 
** 
** 
** 
** 
** 
** 
*/

#include "drawmisc.h"

IconCacheClass::IconCacheClass (void)
{
	IsCached			=FALSE;
	SurfaceLost		=FALSE;
	DrawFrequency	=0;
	CacheSurface	=NULL;
	IconSource		=NULL;
}

IconCacheClass::~IconCacheClass (void)
{
}		  

IconCacheClass	CachedIcons[MAX_CACHED_ICONS];

extern "C"{
IconSetType		IconSetList[MAX_ICON_SETS];
short				IconCacheLookup[MAX_LOOKUP_ENTRIES];
}

int		CachedIconsDrawn=0;		//Counter of number of cache hits
int		UnCachedIconsDrawn=0;	//Counter of number of cache misses
BOOL	CacheMemoryExhausted;	//Flag set if we have run out of video RAM


void Invalidate_Cached_Icons (void) {}
void Restore_Cached_Icons (void) {}
void Register_Icon_Set (void *icon_data , BOOL pre_cache) {};

//
// Prototypes for assembly language procedures in STMPCACH.ASM
//
extern "C" void __cdecl Clear_Icon_Pointers (void) {};
extern "C" void __cdecl Cache_Copy_Icon (void const *icon_ptr ,void * , int) {};
extern "C" int __cdecl Is_Icon_Cached (void const *icon_data , int icon) {return -1;};
extern "C" int __cdecl Get_Icon_Index (void *icon_ptr) {return 0;};
extern "C" int __cdecl Get_Free_Index (void) {return 0;};
extern "C" BOOL __cdecl Cache_New_Icon (int icon_index, void *icon_ptr) {return -1;};
extern "C" int __cdecl Get_Free_Cache_Slot(void) {return -1;}

void IconCacheClass::Draw_It (LPDIRECTDRAWSURFACE dest_surface , int x_pixel, int y_pixel, int window_left , int window_top , int window_width , int window_height) {}



extern	int	CachedIconsDrawn;
extern	int	UnCachedIconsDrawn;


extern "C" void __cdecl Set_Font_Palette_Range(void const *palette, INT start_idx, INT end_idx)
{
}		  


/*
;***************************************************************************
;* VVC::DRAW_LINE -- Scales a virtual viewport to another virtual viewport *
;*                                                                         *
;* INPUT:	WORD sx_pixel 	- the starting x pixel position		   *
;*		WORD sy_pixel	- the starting y pixel position		   *
;*		WORD dx_pixel	- the destination x pixel position	   *
;*		WORD dy_pixel   - the destination y pixel position	   *
;*		WORD color      - the color of the line to draw		   *
;*                                                                         *
;* Bounds Checking: Compares sx_pixel, sy_pixel, dx_pixel and dy_pixel	   *
;*       with the graphic viewport it has been assigned to.		   *
;*                                                                         *
;* HISTORY:                                                                *
;*   06/16/1994 PWG : Created.                                             *
;*   08/30/1994 IML : Fixed clipping bug.				   *
;*=========================================================================*
	PROC	Buffer_Draw_Line C NEAR
	USES	eax,ebx,ecx,edx,esi,edi
*/

void __cdecl Buffer_Draw_Line(void *this_object, int sx, int sy, int dx, int dy, unsigned char color)
{
	unsigned int clip_min_x;
	unsigned int clip_max_x;
	unsigned int clip_min_y;
	unsigned int clip_max_y;
	unsigned int clip_var;
	unsigned int accum;
	unsigned int bpr;
	
	static int _one_time_init = 0;

	//clip_tbl	DD	nada,a_up,a_dwn,nada
	//		DD	a_lft,a_lft,a_dwn,nada
	//		DD	a_rgt,a_up,a_rgt,nada
	//		DD	nada,nada,nada,nada

	static void *_clip_table [4*4] = {0};

	unsigned int int_color = color;
	unsigned int x1_pixel = (unsigned int) sx;
	unsigned int y1_pixel = (unsigned int) sy;
	unsigned int x2_pixel = (unsigned int) dx;
	unsigned int y2_pixel = (unsigned int) dy;

	// CNC_RESPELL_BEGIN B1
	{
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		clip_min_x = 0;
		clip_min_y = 0;
		clip_max_x = (uint32_t)vp->Width;
		bpr = (uint32_t)(vp->Width + vp->XAdd + vp->Pitch);
		clip_max_y = (uint32_t)vp->Height;
		clip_max_x -= 1u;
		clip_max_y -= 1u;
		int32_t eax = (int32_t)x1_pixel;
		int32_t ebx = (int32_t)y1_pixel;
		int32_t ecx = (int32_t)x2_pixel;
		int32_t edx = (int32_t)y2_pixel;
		int32_t cminx = (int32_t)clip_min_x;
		int32_t cmaxx = (int32_t)clip_max_x;
		int32_t cminy = (int32_t)clip_min_y;
		int32_t cmaxy = (int32_t)clip_max_y;
		bool need_clip = false;
		if (!(eax >= cminx)) need_clip = true;
		if (eax > cmaxx) need_clip = true;
		if (!(ebx >= cminy)) need_clip = true;
		if (ebx > cmaxy) need_clip = true;
		if (!(ecx >= cminx)) need_clip = true;
		if (ecx > cmaxx) need_clip = true;
		if (!(edx >= cminy)) need_clip = true;
		if (edx > cmaxy) need_clip = true;
		if (need_clip) {
			for (;;) {
				uint32_t bits1 = 0;
				if (!(ebx >= cminy)) bits1 |= 1u;
				if (ebx > cmaxy) bits1 |= 2u;
				if (!(eax >= cminx)) bits1 |= 4u;
				if (eax > cmaxx) bits1 |= 8u;
				{
					int32_t t = eax;
					eax = ecx;
					ecx = t;
					t = ebx;
					ebx = edx;
					edx = t;
				}
				uint32_t bits2 = 0;
				if (!(ebx >= cminy)) bits2 |= 1u;
				if (ebx > cmaxy) bits2 |= 2u;
				if (!(eax >= cminx)) bits2 |= 4u;
				if (eax > cmaxx) bits2 |= 8u;
				if ((bits1 | bits2) == 0) break;
				if ((bits1 & bits2) != 0) return;
				for (int phase = 0; phase != 2; phase++) {
					uint32_t dbits = (phase == 0) ? bits2 : bits1;
					bool carried = false;
					if (dbits == 1u || dbits == 9u) {
						int32_t esi = cminy;
						int32_t num = (int32_t)((uint32_t)(esi - ebx) * (uint32_t)(ecx - eax));
						eax = eax + num / (edx - ebx);
						ebx = esi;
						carried = true;
					} else if (dbits == 2u || dbits == 6u) {
						int32_t esi = -cmaxy;
						ebx = -ebx;
						edx = -edx;
						int32_t num = (int32_t)((uint32_t)(esi - ebx) * (uint32_t)(ecx - eax));
						eax = eax + num / (edx - ebx);
						ebx = esi;
						ebx = -ebx;
						edx = -edx;
						carried = true;
					} else if (dbits == 4u || dbits == 5u) {
						int32_t esi = cminx;
						int32_t num = (int32_t)((uint32_t)(esi - eax) * (uint32_t)(edx - ebx));
						ebx = ebx + num / (ecx - eax);
						eax = esi;
						carried = true;
					} else if (dbits == 8u || dbits == 10u) {
						int32_t esi = -cmaxx;
						eax = -eax;
						ecx = -ecx;
						int32_t num = (int32_t)((uint32_t)(esi - eax) * (uint32_t)(edx - ebx));
						ebx = ebx + num / (ecx - eax);
						eax = esi;
						eax = -eax;
						ecx = -ecx;
						carried = true;
					}
					if (phase == 0) {
						if (carried) break;
						int32_t t = eax;
						eax = ecx;
						ecx = t;
						t = ebx;
						ebx = edx;
						edx = t;
					}
				}
			}
		}
		int32_t dy = edx - ebx;
		if (dy == 0) {
			if (!(eax >= ecx)) {
			} else {
				int32_t t = eax;
				eax = ecx;
				ecx = t;
			}
			int32_t len = ecx - eax + 1;
			unsigned char *p = base + (uint32_t)ebx * bpr + (uint32_t)eax;
			memset(p, (int)color, (size_t)len);
			return;
		}
		if (!(dy > 0)) {
			edx = -dy;
			{
				int32_t t = eax;
				eax = ecx;
				ecx = t;
			}
			ebx -= edx;
		} else {
			edx = dy;
		}
		unsigned char *page = base + (uint32_t)ebx * bpr;
		int32_t step = 1;
		int32_t dx = ecx - eax;
		if (dx == 0) {
			int32_t count = edx + 1;
			unsigned char *p = page + (uint32_t)eax;
			for (int32_t i = 0; i != count; i++) {
				*p = (unsigned char)color;
				p += bpr;
			}
			return;
		}
		if (!(dx > 0)) {
			ecx = -dx;
			step = -1;
		} else {
			ecx = dx;
		}
		if (ecx >= edx) {
			int32_t greater = ecx;
			int32_t acc = ecx / 2;
			unsigned char *p = page + (uint32_t)eax;
			int32_t counter = ecx;
			for (;;) {
				*p = (unsigned char)color;
				counter -= 1;
				if (!(counter >= 0)) break;
				p += step;
				acc -= edx;
				if (acc >= 0) continue;
				acc += greater;
				p += bpr;
			}
			return;
		}
		{
			int32_t t = ecx;
			ecx = edx;
			edx = t;
		}
		{
			int32_t greater = ecx;
			int32_t acc = ecx / 2;
			unsigned char *p = page + (uint32_t)eax;
			int32_t counter = ecx;
			for (;;) {
				*p = (unsigned char)color;
				counter -= 1;
				if (!(counter >= 0)) break;
				p += bpr;
				acc -= edx;
				if (acc >= 0) continue;
				acc += greater;
				p += step;
			}
		}
	}
	// CNC_RESPELL_END B1
}





/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood 32 bit Library                  *
;*                                                                         *
;*                    File Name : DRAWLINE.ASM                             *
;*                                                                         *
;*                   Programmer : Phil W. Gorrow                           *
;*                                                                         *
;*                   Start Date : June 16, 1994                            *
;*                                                                         *
;*                  Last Update : August 30, 1994   [IML]                  *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   VVC::Scale -- Scales a virtual viewport to another virtual viewport   *
;*   Normal_Draw -- jump loc for drawing  scaled line of normal pixel      *
;*   __DRAW_LINE -- Assembly routine to draw a line                        *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

INCLUDE ".\drawbuff.inc"
INCLUDE ".\gbuffer.inc"


CODESEG
*/


/*
;***************************************************************************
;* VVC::DRAW_LINE -- Scales a virtual viewport to another virtual viewport *
;*                                                                         *
;* INPUT:	WORD sx_pixel 	- the starting x pixel position		   *
;*		WORD sy_pixel	- the starting y pixel position		   *
;*		WORD dx_pixel	- the destination x pixel position	   *
;*		WORD dy_pixel   - the destination y pixel position	   *
;*		WORD color      - the color of the line to draw		   *
;*                                                                         *
;* Bounds Checking: Compares sx_pixel, sy_pixel, dx_pixel and dy_pixel	   *
;*       with the graphic viewport it has been assigned to.		   *
;*                                                                         *
;* HISTORY:                                                                *
;*   06/16/1994 PWG : Created.                                             *
;*   08/30/1994 IML : Fixed clipping bug.				   *
;*=========================================================================*
	PROC	Buffer_Draw_Line C NEAR
	USES	eax,ebx,ecx,edx,esi,edi

	;*==================================================================
	;* Define the arguements that the function takes.
	;*==================================================================
	ARG	this_object:DWORD	; associated graphic view port
	ARG	x1_pixel:DWORD		; the start x pixel position
	ARG	y1_pixel:DWORD		; the start y pixel position
	ARG	x2_pixel:DWORD		; the dest x pixel position
	ARG	y2_pixel:DWORD		; the dest y pixel position
	ARG	color:DWORD		; the color we are drawing

	;*==================================================================
	;* Define the local variables that we will use on the stack
	;*==================================================================
	LOCAL	clip_min_x:DWORD
	LOCAL	clip_max_x:DWORD
	LOCAL	clip_min_y:DWORD
	LOCAL	clip_max_y:DWORD
	LOCAL	clip_var:DWORD
	LOCAL	accum:DWORD
	LOCAL	bpr:DWORD

	;*==================================================================
	;* Take care of find the clip minimum and maximums
	;*==================================================================
	mov	ebx,[this_object]
	xor	eax,eax
	mov	[clip_min_x],eax
	mov	[clip_min_y],eax
	mov	eax,[(GraphicViewPort ebx).GVPWidth]
	mov	[clip_max_x],eax
	add	eax,[(GraphicViewPort ebx).GVPXAdd]
	add	eax,[(GraphicViewPort ebx).GVPPitch]
	mov	[bpr],eax
	mov	eax,[(GraphicViewPort ebx).GVPHeight]
	mov	[clip_max_y],eax

	;*==================================================================
	;* Adjust max pixels as they are tested inclusively.
	;*==================================================================
	dec	[clip_max_x]
	dec	[clip_max_y]

	;*==================================================================
	;* Set the registers with the data for drawing the line
	;*==================================================================
	mov	eax,[x1_pixel]		; eax = start x pixel position
	mov	ebx,[y1_pixel]		; ebx = start y pixel position
	mov	ecx,[x2_pixel]		; ecx = dest x pixel position
	mov	edx,[y2_pixel]		; edx = dest y pixel position

	;*==================================================================
	;* This is the section that "pushes" the line into bounds.
	;* I have marked the section with PORTABLE start and end to signify
	;* how much of this routine is 100% portable between graphics modes.
	;* It was just as easy to have variables as it would be for constants
	;* so the global vars ClipMaxX,ClipMinY,ClipMaxX,ClipMinY are used
	;* to clip the line (default is the screen)
	;* PORTABLE start
	;*==================================================================

	cmp	eax,[clip_min_x]
	jl	short ??clip_it
	cmp	eax,[clip_max_x]
	jg	short ??clip_it
	cmp	ebx,[clip_min_y]
	jl	short ??clip_it
	cmp	ebx,[clip_max_y]
	jg	short ??clip_it
	cmp	ecx,[clip_min_x]
	jl	short ??clip_it
	cmp	ecx,[clip_max_x]
	jg	short ??clip_it
	cmp	edx,[clip_min_y]
	jl	short ??clip_it
	cmp	edx,[clip_max_y]
	jle	short ??on_screen

	;*==================================================================
	;* Takes care off clipping the line.
	;*==================================================================
??clip_it:
	call	NEAR PTR ??set_bits
	xchg	eax,ecx
	xchg	ebx,edx
	mov	edi,esi
	call	NEAR PTR ??set_bits
	mov	[clip_var],edi
	or	[clip_var],esi
	jz	short ??on_screen
	test	edi,esi
	jne	short ??off_screen
	shl	esi,2
	call	[DWORD PTR cs:??clip_tbl+esi]
	jc	??clip_it
	xchg	eax,ecx
	xchg	ebx,edx
	shl	edi,2
	call	[DWORD PTR cs:??clip_tbl+edi]
	jmp	??clip_it

??on_screen:
	jmp	??draw_it

??off_screen:
	jmp	??out

	;*==================================================================
	;* Jump table for clipping conditions
	;*==================================================================
??clip_tbl	DD	??nada,??a_up,??a_dwn,??nada
		DD	??a_lft,??a_lft,??a_dwn,??nada
		DD	??a_rgt,??a_up,??a_rgt,??nada
		DD	??nada,??nada,??nada,??nada

??nada:
	clc
	retn

??a_up:
	mov	esi,[clip_min_y]
	call	NEAR PTR ??clip_vert
	stc
	retn

??a_dwn:
	mov	esi,[clip_max_y]
	neg	esi
	neg	ebx
	neg	edx
	call	NEAR PTR ??clip_vert
	neg	ebx
	neg	edx
	stc
	retn

	;*==================================================================
	;* xa'=xa+[(miny-ya)(xb-xa)/(yb-ya)]
	;*==================================================================
??clip_vert:
	push	edx
	push	eax
	mov	[clip_var],edx		; clip_var = yb
	sub	[clip_var],ebx		; clip_var = (yb-ya)
	neg	eax			; eax=-xa
	add	eax,ecx			; (ebx-xa)
	mov	edx,esi			; edx=miny
	sub	edx,ebx			; edx=(miny-ya)
	imul	edx
	idiv	[clip_var]
	pop	edx
	add	eax,edx
	pop	edx
	mov	ebx,esi
	retn

??a_lft:
	mov	esi,[clip_min_x]
	call	NEAR PTR ??clip_horiz
	stc
	retn

??a_rgt:
	mov	esi,[clip_max_x]
	neg	eax
	neg	ecx
	neg	esi
	call	NEAR PTR ??clip_horiz
	neg	eax
	neg	ecx
	stc
	retn

	;*==================================================================
	;* ya'=ya+[(minx-xa)(yb-ya)/(xb-xa)]
	;*==================================================================
??clip_horiz:
	push	edx
	mov	[clip_var],ecx		; clip_var = xb
	sub	[clip_var],eax		; clip_var = (xb-xa)
	sub	edx,ebx			; edx = (yb-ya)
	neg	eax			; eax = -xa
	add	eax,esi			; eax = (minx-xa)
	imul	edx			; eax = (minx-xa)(yb-ya)
	idiv	[clip_var]		; eax = (minx-xa)(yb-ya)/(xb-xa)
	add	ebx,eax			; ebx = xa+[(minx-xa)(yb-ya)/(xb-xa)]
	pop	edx
	mov	eax,esi
	retn

	;*==================================================================
	;* Sets the condition bits
	;*==================================================================
??set_bits:
	xor	esi,esi
	cmp	ebx,[clip_min_y]	; if y >= top its not up
	jge	short ??a_not_up
	or	esi,1

??a_not_up:
	cmp	ebx,[clip_max_y]	; if y <= bottom its not down
	jle	short ??a_not_down
	or	esi,2

??a_not_down:
	cmp	eax,[clip_min_x]   	; if x >= left its not left
	jge	short ??a_not_left
	or	esi,4

??a_not_left:
	cmp	eax,[clip_max_x]	; if x <= right its not right
	jle	short ??a_not_right
	or	esi,8

??a_not_right:
	retn

	;*==================================================================
	;* Draw the line to the screen.
	;* PORTABLE end
	;*==================================================================
??draw_it:
	sub	edx,ebx			; see if line is being draw down
	jnz	short ??not_hline	; if not then its not a hline
	jmp	short ??hline		; do special case h line

??not_hline:
	jg	short ??down		; if so there is no need to rev it
	neg	edx			; negate for actual pixel length
	xchg	eax,ecx			; swap x's to rev line draw
	sub	ebx,edx			; get old edx

??down:
	push	edx
	push	eax
	mov	eax,[bpr]
	mul	ebx
	mov	ebx,eax
	mov	eax,[this_object]
	add	ebx,[(GraphicViewPort eax).GVPOffset]
	pop	eax
	pop	edx

	mov	esi,1			; assume a right mover
	sub	ecx,eax			; see if line is right
	jnz	short ??not_vline	; see if its a vertical line
	jmp	??vline

??not_vline:
	jg	short ??right		; if so, the difference = length

??left:
	neg	ecx			; else negate for actual pixel length
	neg	esi			; negate counter to move left

??right:
	cmp	ecx,edx			; is it a horiz or vert line
	jge	short ??horiz		; if ecx > edx then |x|>|y| or horiz

??vert:
	xchg	ecx,edx			; make ecx greater and edx lesser
	mov	edi,ecx			; set greater
	mov	[accum],ecx		; set accumulator to 1/2 greater
	shr	[accum],1

	;*==================================================================
	;* at this point ...
	;* eax=xpos ; ebx=page line offset; ecx=counter; edx=lesser; edi=greater;
	;* esi=adder; accum=accumulator
	;* in a vertical loop the adder is conditional and the inc constant
	;*==================================================================
??vert_loop:
	add	ebx,eax
	mov	eax,[color]

??v_midloop:
	mov	[ebx],al
	dec	ecx
	jl	??out
	add	ebx,[bpr]
	sub	[accum],edx		; sub the lesser
	jge	??v_midloop		; any line could be new
	add	[accum],edi		; add greater for new accum
	add	ebx,esi			; next pixel over
	jmp	??v_midloop

??horiz:
	mov	edi,ecx			; set greater
	mov	[accum],ecx		; set accumulator to 1/2 greater
	shr	[accum],1

	;*==================================================================
	;* at this point ...
	;* eax=xpos ; ebx=page line offset; ecx=counter; edx=lesser; edi=greater;
	;* esi=adder; accum=accumulator
	;* in a vertical loop the adder is conditional and the inc constant
	;*==================================================================
??horiz_loop:
	add	ebx,eax
	mov	eax,[color]

??h_midloop:
	mov	[ebx],al
	dec	ecx				; dec counter
	jl	??out				; end of line
	add	ebx,esi
	sub     [accum],edx			; sub the lesser
	jge	??h_midloop
	add	[accum],edi			; add greater for new accum
	add	ebx,[bpr]			; goto next line
	jmp	??h_midloop

	;*==================================================================
	;* Special case routine for horizontal line draws
	;*==================================================================
??hline:
	cmp	eax,ecx			; make eax < ecx
	jl	short ??hl_ac
	xchg	eax,ecx

??hl_ac:
	sub	ecx,eax			; get len
	inc	ecx

	push	edx
	push	eax
	mov	eax,[bpr]
	mul	ebx
	mov	ebx,eax
	mov	eax,[this_object]
	add	ebx,[(GraphicViewPort eax).GVPOffset]
	pop	eax
	pop	edx
	add	ebx,eax
	mov	edi,ebx
	cmp	ecx,15
	jg	??big_line
	mov	al,[byte color]
	rep	stosb			; write as many words as possible
	jmp	short ??out		; get outt


??big_line:
	mov	al,[byte color]
	mov	ah,al
	mov     ebx,eax
	shl	eax,16
	mov	ax,bx
	test	edi,3
	jz	??aligned
	mov	[edi],al
	inc	edi
	dec	ecx
	test	edi,3
	jz	??aligned
	mov	[edi],al
	inc	edi
	dec	ecx
	test	edi,3
	jz	??aligned
	mov	[edi],al
	inc	edi
	dec	ecx

??aligned:
	mov	ebx,ecx
	shr	ecx,2
	rep	stosd
	mov	ecx,ebx
	and	ecx,3
	rep	stosb
	jmp	??out


	;*==================================================================
	;* a special case routine for vertical line draws
	;*==================================================================
??vline:
	mov	ecx,edx			; get length of line to draw
	inc	ecx
	add	ebx,eax
	mov	eax,[color]

??vl_loop:
	mov	[ebx],al		; store bit
	add	ebx,[bpr]
	dec	ecx
	jnz	??vl_loop

??out:
	ret
	ENDP	Buffer_Draw_Line


*/















/*

;***************************************************************************
;* GVPC::FILL_RECT -- Fills a rectangular region of a graphic view port	   *
;*                                                                         *
;* INPUT:	WORD the left hand x pixel position of region		   *
;*		WORD the upper x pixel position of region		   *
;*		WORD the right hand x pixel position of region		   *
;*		WORD the lower x pixel position of region		   *
;*		UBYTE the color (optional) to clear the view port to	   *
;*                                                                         *
;* OUTPUT:      none                                                       *
;*                                                                         *
;* NOTE:	This function is optimized to handle viewport with no XAdd *
;*		value.  It also handles DWORD aligning the destination	   *
;*		when speed can be gained by doing it.			   *
;* HISTORY:                                                                *
;*   06/07/1994 PWG : Created.                                             *
;*=========================================================================*
*/ 

/*
;******************************************************************************
; Much testing was done to determine that only when there are 14 or more bytes
; being copied does it speed the time it takes to do copies in this algorithm.
; For this reason and because 1 and 2 byte copies crash, is the special case
; used.  SKB 4/21/94.  Tested on 486 66mhz.  Copied by PWG 6/7/04.
*/ 
#define OPTIMAL_BYTE_COPY	14


void __cdecl Buffer_Fill_Rect(void *thisptr, int sx, int sy, int dx, int dy, unsigned char color)
{
/*
	;*===================================================================
	;* define the arguements that our function takes.
	;*===================================================================
	ARG    	this_object:DWORD			; this is a member function
	ARG	x1_pixel:WORD
	ARG	y1_pixel:WORD
	ARG	x2_pixel:WORD
	ARG	y2_pixel:WORD
	ARG    	color:BYTE			; what color should we clear to
*/
	
	void *this_object = thisptr;
	int x1_pixel = sx;
	int y1_pixel = sy;
	int x2_pixel = dx;
	int y2_pixel = dy;
	
/*
	;*===================================================================
	; Define some locals so that we can handle things quickly
	;*===================================================================
	LOCAL	VPwidth:DWORD		; the width of the viewport
	LOCAL	VPheight:DWORD		; the height of the viewport
	LOCAL	VPxadd:DWORD		; the additional x offset of viewport
	LOCAL	VPbpr:DWORD		; the number of bytes per row of viewport
*/

	int VPwidth;
	int VPheight;
	int VPxadd;
	int VPbpr;

	int local_ebp;	                      // Can't use ebp

	// CNC_RESPELL_BEGIN B2
	{
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		VPwidth = vp->Width;
		VPheight = vp->Height;
		VPxadd = vp->XAdd + vp->Pitch;
		VPbpr = VPwidth + VPxadd;
		int32_t eax = x1_pixel;
		int32_t ebx = y1_pixel;
		int32_t ecx = x2_pixel;
		int32_t edx = y2_pixel;
		if (!(eax >= ecx)) {
		} else {
			int32_t t = eax;
			eax = ecx;
			ecx = t;
		}
		ecx -= eax;
		if (!(ebx >= edx)) {
		} else {
			int32_t t = ebx;
			ebx = edx;
			edx = t;
		}
		edx -= ebx;
		ecx += 1;
		edx += 1;
		if (eax >= VPwidth) return;
		if ((uint32_t)eax >= (uint32_t)VPwidth) {
			ecx += eax;
			eax = 0;
		}
		if (ebx >= VPheight) return;
		if ((uint32_t)ebx >= (uint32_t)VPheight) {
			edx += ebx;
			ebx = 0;
		}
		{
			int32_t t = VPwidth - eax - ecx;
			if (!(t >= 0)) ecx += t;
		}
		{
			int32_t t = VPheight - ebx - edx;
			if (!(t >= 0)) edx += t;
		}
		if (ecx == 0 || edx == 0) return;
		if ((uint32_t)ecx > (uint32_t)VPwidth) return;
		if ((uint32_t)edx > (uint32_t)VPheight) return;
		unsigned char *dst = base + (uint32_t)eax + (uint32_t)ebx * (uint32_t)VPbpr;
		int32_t row_adj = VPxadd - (ecx - VPwidth);
		for (int32_t r = 0; r != edx; r++) {
			memset(dst, (int)color, (size_t)ecx);
			dst += (uint32_t)ecx + (uint32_t)row_adj;
		}
	}
	// CNC_RESPELL_END B2
}




/*
;***************************************************************************
;* VVPC::CLEAR -- Clears a virtual viewport instance                       *
;*                                                                         *
;* INPUT:	UBYTE the color (optional) to clear the view port to	   *
;*                                                                         *
;* OUTPUT:      none                                                       *
;*                                                                         *
;* NOTE:	This function is optimized to handle viewport with no XAdd *
;*		value.  It also handles DWORD aligning the destination	   *
;*		when speed can be gained by doing it.			   *
;* HISTORY:                                                                *
;*   06/07/1994 PWG : Created.                                             *
;*   08/23/1994 SKB : Clear the direction flag to always go forward.       *
;*=========================================================================*
*/
void	__cdecl Buffer_Clear(void *this_object, unsigned char color)
{
	unsigned int local_color = color;

	// CNC_RESPELL_BEGIN B3
	{
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *dst = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		uint32_t width = (uint32_t)vp->Width;
		uint32_t xadd = (uint32_t)(vp->XAdd + vp->Pitch);
		uint32_t h = (uint32_t)vp->Height;
		do {
			memset(dst, (int)color, width);
			dst += width + xadd;
		} while (--h != 0);
	}
	// CNC_RESPELL_END B3
}














BOOL __cdecl Linear_Blit_To_Linear(	void *this_object, void * dest, int x_pixel, int y_pixel, int dest_x0, int dest_y0, int pixel_width, int pixel_height, BOOL trans)
{
/*
	;*===================================================================
	;* define the arguements that our function takes.
	;*===================================================================
	ARG    	this_object :DWORD		; this is a member function
	ARG	dest        :DWORD		; what are we blitting to
	ARG	x_pixel     :DWORD		; x pixel position in source
	ARG	y_pixel     :DWORD		; y pixel position in source
	ARG	dest_x0     :dword
	ARG	dest_y0     :dword
	ARG	pixel_width :DWORD		; width of rectangle to blit
	ARG	pixel_height:DWORD		; height of rectangle to blit
	ARG	trans       :DWORD			; do we deal with transparents?

	;*===================================================================
	; Define some locals so that we can handle things quickly
	;*===================================================================
	LOCAL 	x1_pixel :dword
	LOCAL	y1_pixel :dword
	LOCAL	dest_x1 : dword
	LOCAL	dest_y1 : dword
	LOCAL	scr_ajust_width:DWORD
	LOCAL	dest_ajust_width:DWORD
        LOCAL	source_area :  dword
        LOCAL	dest_area :  dword
*/
	
	int	x1_pixel;
	int	y1_pixel;
	int	dest_x1;
	int	dest_y1;
	int	scr_adjust_width;
	int	dest_adjust_width;
	int	source_area;
	int	dest_area;
	
	// CNC_RESPELL_BEGIN B4
	{
		GraphicViewPortClass *svp = (GraphicViewPortClass *)this_object;
		GraphicViewPortClass *dvp = (GraphicViewPortClass *)dest;
		x1_pixel = (int)((uint32_t)x_pixel + (uint32_t)pixel_width);
		y1_pixel = (int)((uint32_t)y_pixel + (uint32_t)pixel_height);
		{
			uint32_t code0 = 0;
			uint32_t code1 = 0;
			code0 = (uint32_t)(((x_pixel >> 31) & 1) * 8);
			code0 |= (uint32_t)((((int32_t)((uint32_t)x_pixel - (uint32_t)(svp->Width + 1)) >> 31) & 1) * 4);
			code0 |= (uint32_t)(((y_pixel >> 31) & 1) * 2);
			code0 |= (uint32_t)((((int32_t)((uint32_t)y_pixel - (uint32_t)(svp->Height + 1)) >> 31) & 1));
			code0 ^= 5u;
			code1 = (uint32_t)(((x1_pixel >> 31) & 1) * 8);
			code1 |= (uint32_t)((((int32_t)((uint32_t)x1_pixel - (uint32_t)(svp->Width + 1)) >> 31) & 1) * 4);
			code1 |= (uint32_t)(((y1_pixel >> 31) & 1) * 2);
			code1 |= (uint32_t)((((int32_t)((uint32_t)y1_pixel - (uint32_t)(svp->Height + 1)) >> 31) & 1));
			code1 ^= 5u;
			if ((code0 & code1) != 0) {
				return (BOOL)(int32_t)(((uint32_t)y1_pixel - (uint32_t)(svp->Height + 1)) & ~0xffu | (code0 & 0xffu));
			}
			if ((code0 | code1) != 0) {
				if ((code0 & 8u) != 0) x_pixel = 0;
				if ((code0 & 2u) != 0) y_pixel = 0;
				if ((code1 & 4u) != 0) x1_pixel = svp->Width;
				if ((code1 & 1u) != 0) y1_pixel = svp->Height;
			}
		}
		dest_x1 = (int)((uint32_t)dest_x0 - (uint32_t)x_pixel + (uint32_t)x1_pixel);
		dest_y1 = (int)((uint32_t)dest_y0 - (uint32_t)y_pixel + (uint32_t)y1_pixel);
		{
			uint32_t code0 = 0;
			uint32_t code1 = 0;
			code0 = (uint32_t)(((dest_x0 >> 31) & 1) * 8);
			code0 |= (uint32_t)((((int32_t)((uint32_t)dest_x0 - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4);
			code0 |= (uint32_t)(((dest_y0 >> 31) & 1) * 2);
			code0 |= (uint32_t)((((int32_t)((uint32_t)dest_y0 - (uint32_t)(dvp->Height + 1)) >> 31) & 1));
			code0 ^= 5u;
			code1 = (uint32_t)(((dest_x1 >> 31) & 1) * 8);
			code1 |= (uint32_t)((((int32_t)((uint32_t)dest_x1 - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4);
			code1 |= (uint32_t)(((dest_y1 >> 31) & 1) * 2);
			code1 |= (uint32_t)((((int32_t)((uint32_t)dest_y1 - (uint32_t)(dvp->Height + 1)) >> 31) & 1));
			code1 ^= 5u;
			if ((code0 & code1) != 0) {
				return (BOOL)(int32_t)(((uint32_t)dest_y1 - (uint32_t)(dvp->Height + 1)) & ~0xffu | (code0 & 0xffu));
			}
			if ((code0 | code1) != 0) {
				if ((code0 & 8u) != 0) {
					int32_t t = dest_x0;
					dest_x0 = 0;
					x_pixel = (int)((uint32_t)x_pixel - (uint32_t)t);
				}
				if ((code0 & 2u) != 0) {
					int32_t t = dest_y0;
					dest_y0 = 0;
					y_pixel = (int)((uint32_t)y_pixel - (uint32_t)t);
				}
				if ((code1 & 4u) != 0) {
					int32_t t = dest_x1;
					dest_x1 = dvp->Width;
					x1_pixel = (int)((uint32_t)x1_pixel - (uint32_t)(t - dest_x1));
				}
				if ((code1 & 1u) != 0) {
					int32_t t = dest_y1;
					dest_y1 = dvp->Height;
					y1_pixel = (int)((uint32_t)y1_pixel - (uint32_t)(t - dest_y1));
				}
			}
		}
		unsigned char *sbase = (unsigned char *)(uintptr_t)(unsigned int)svp->Offset;
		unsigned char *dbase = (unsigned char *)(uintptr_t)(unsigned int)dvp->Offset;
		uint32_t src_bpr = (uint32_t)(svp->XAdd + svp->Width + svp->Pitch);
		uint32_t dst_bpr = (uint32_t)(dvp->XAdd + dvp->Width + dvp->Pitch);
		source_area = (int)src_bpr;
		dest_area = (int)dst_bpr;
		scr_adjust_width = (int)(src_bpr + (uint32_t)x_pixel - (uint32_t)x1_pixel);
		dest_adjust_width = (int)dst_bpr;
		unsigned char *srcp = sbase + (uint32_t)x_pixel + (uint32_t)y_pixel * src_bpr;
		unsigned char *dstp = dbase + (uint32_t)dest_x0 + (uint32_t)dest_y0 * dst_bpr;
		int32_t width = dest_x1 - dest_x0;
		if (!(width > 0)) return (BOOL)width;
		dest_adjust_width = (int)(dst_bpr - (uint32_t)width);
		int32_t rows = dest_y1 - dest_y0;
		if (!(rows > 0)) return (BOOL)width;
		uint32_t saddr = (uint32_t)(uintptr_t)srcp;
		uint32_t daddr = (uint32_t)(uintptr_t)dstp;
		if (saddr == daddr) return (BOOL)width;
		int is_trans = (trans & 1) != 0;
		if ((int32_t)saddr >= (int32_t)daddr) {
			if (is_trans) {
				for (int32_t r = rows - 1; r >= 0; r--) {
					unsigned char *srow = srcp + (uint32_t)r * src_bpr;
					unsigned char *drow = dstp + (uint32_t)r * dst_bpr;
					for (int32_t c = width - 1; c >= 0; c--) {
						unsigned char v = srow[c];
						if (v != 0) drow[c] = v;
					}
				}
				return (BOOL)(width / 32);
			}
			for (int32_t r = rows - 1; r >= 0; r--) {
				unsigned char *srow = srcp + (uint32_t)r * src_bpr;
				unsigned char *drow = dstp + (uint32_t)r * dst_bpr;
				for (int32_t c = width - 1; c >= 0; c--) {
					drow[c] = srow[c];
				}
			}
			return (BOOL)width;
		}
		if (is_trans) {
			unsigned char *sp = srcp;
			unsigned char *dp = dstp;
			for (int32_t r = 0; r != rows; r++) {
				for (int32_t c = 0; c != width; c++) {
					unsigned char v = *sp++;
					if (v != 0) *dp = v;
					dp++;
				}
				sp += (uint32_t)scr_adjust_width;
				dp += (uint32_t)dest_adjust_width;
			}
			return (BOOL)(width / 32);
		}
		{
			unsigned char *sp = srcp;
			unsigned char *dp = dstp;
			for (int32_t r = 0; r != rows; r++) {
				memcpy(dp, sp, (size_t)width);
				sp += (uint32_t)width + (uint32_t)scr_adjust_width;
				dp += (uint32_t)width + (uint32_t)dest_adjust_width;
			}
		}
		return (BOOL)width;
	}
	// CNC_RESPELL_END B4
}












/*
;***************************************************************************
;* VVC::SCALE -- Scales a virtual viewport to another virtual viewport     *
;*                                                                         *
;* INPUT:                                                                  *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   06/16/1994 PWG : Created.                                             *
;*=========================================================================*
	PROC	Linear_Scale_To_Linear C NEAR
	USES	eax,ebx,ecx,edx,esi,edi
*/

// Ran out of registers so had to use ebp. ST - 12/19/2018 6:22PM
#pragma warning (push)
#pragma warning (disable : 4731)

BOOL __cdecl Linear_Scale_To_Linear(void *this_object, void *dest, int src_x, int src_y, int dst_x, int dst_y, int src_width, int src_height, int dst_width, int dst_height, BOOL trans, char *remap)
{
/*			  

	;*===================================================================
	;* Define the arguements that our function takes.
	;*===================================================================
	ARG	this_object:DWORD		; pointer to source view port
	ARG	dest:DWORD		; pointer to destination view port
	ARG	src_x:DWORD		; source x offset into view port
	ARG	src_y:DWORD		; source y offset into view port
	ARG	dst_x:DWORD		; dest x offset into view port
	ARG	dst_y:DWORD		; dest y offset into view port
	ARG	src_width:DWORD		; width of source rectangle
	ARG	src_height:DWORD	; height of source rectangle
	ARG	dst_width:DWORD		; width of dest rectangle
	ARG	dst_height:DWORD	; width of dest height
	ARG	trans:DWORD		; is this transparent?
	ARG	remap:DWORD		; pointer to table to remap source

	;*===================================================================
	;* Define local variables to hold the viewport characteristics
	;*===================================================================
	local	src_x0 : dword
	local	src_y0 : dword
	local	src_x1 : dword
	local	src_y1 : dword

	local	dst_x0 : dword
	local	dst_y0 : dword
	local	dst_x1 : dword
	local	dst_y1 : dword

	local	src_win_width : dword
	local	dst_win_width : dword
	local	dy_intr : dword
	local	dy_frac : dword
	local	dy_acc  : dword
	local	dx_frac : dword

	local	counter_x     : dword
	local	counter_y     : dword
	local	remap_counter :dword
	local	entry : dword
*/
	
	int src_x0;
	int src_y0;
	int src_x1;
	int src_y1;

	int dst_x0;
	int dst_y0;
	int dst_x1;
	int dst_y1;

	int src_win_width;
	int dst_win_width;
	int dy_intr;
	int dy_frac;
	int dy_acc;
	int dx_frac;

	int counter_x;
	int counter_y;
	int remap_counter;
	int entry;
	
	
	// CNC_RESPELL_BEGIN B5
	{
		if (dst_width == 0 || dst_height == 0 || src_width == 0 || src_height == 0) return 0;
		src_x0 = src_x;
		src_y0 = src_y;
		src_x1 = (int)((uint32_t)src_x + (uint32_t)src_width);
		src_y1 = (int)((uint32_t)src_y + (uint32_t)src_height);
		dst_x0 = dst_x;
		dst_y0 = dst_y;
		dst_x1 = (int)((uint32_t)dst_x + (uint32_t)dst_width);
		dst_y1 = (int)((uint32_t)dst_y + (uint32_t)dst_height);
		GraphicViewPortClass *svp = (GraphicViewPortClass *)this_object;
		GraphicViewPortClass *dvp = (GraphicViewPortClass *)dest;
		{
			uint32_t code0 = 0;
			uint32_t code1 = 0;
			code0 = (uint32_t)(((src_x0 >> 31) & 1) * 8);
			code0 |= (uint32_t)((((int32_t)((uint32_t)src_x0 - (uint32_t)(svp->Width + 1)) >> 31) & 1) * 4);
			code0 |= (uint32_t)(((src_y0 >> 31) & 1) * 2);
			code0 |= (uint32_t)((((int32_t)((uint32_t)src_y0 - (uint32_t)(svp->Height + 1)) >> 31) & 1));
			code0 ^= 5u;
			code1 = (uint32_t)(((src_x1 >> 31) & 1) * 8);
			code1 |= (uint32_t)((((int32_t)((uint32_t)src_x1 - (uint32_t)(svp->Width + 1)) >> 31) & 1) * 4);
			code1 |= (uint32_t)(((src_y1 >> 31) & 1) * 2);
			code1 |= (uint32_t)((((int32_t)((uint32_t)src_y1 - (uint32_t)(svp->Height + 1)) >> 31) & 1));
			code1 ^= 5u;
			if ((code0 & code1) != 0) {
				return (BOOL)(int32_t)(((uint32_t)src_y1 - (uint32_t)(svp->Height + 1)) & ~0xffu | (code0 & 0xffu));
			}
			if ((code0 | code1) != 0) {
				if ((code0 & 8u) != 0) {
					src_x0 = 0;
					int32_t t = (int32_t)((0u - (uint32_t)src_x) * (uint32_t)dst_width);
					dst_x0 = dst_x + t / src_width;
				}
				if ((code0 & 2u) != 0) {
					src_y0 = 0;
					int32_t t = (int32_t)((0u - (uint32_t)src_y) * (uint32_t)dst_height);
					dst_y0 = dst_y + t / src_height;
				}
				if ((code1 & 4u) != 0) {
					src_x1 = svp->Width;
					int32_t t = (int32_t)(((uint32_t)svp->Width - (uint32_t)src_x) * (uint32_t)dst_width);
					dst_x1 = dst_x + t / src_width;
				}
				if ((code1 & 1u) != 0) {
					src_y1 = svp->Height;
					int32_t t = (int32_t)(((uint32_t)svp->Height - (uint32_t)src_y) * (uint32_t)dst_height);
					dst_y1 = dst_y + t / src_height;
				}
			}
		}
		{
			uint32_t code0 = 0;
			uint32_t code1 = 0;
			code0 = (uint32_t)(((dst_x0 >> 31) & 1) * 8);
			code0 |= (uint32_t)((((int32_t)((uint32_t)dst_x0 - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4);
			code0 |= (uint32_t)(((dst_y0 >> 31) & 1) * 2);
			code0 |= (uint32_t)((((int32_t)((uint32_t)dst_y0 - (uint32_t)(dvp->Height + 1)) >> 31) & 1));
			code0 ^= 5u;
			code1 = (uint32_t)(((dst_x1 >> 31) & 1) * 8);
			code1 |= (uint32_t)((((int32_t)((uint32_t)dst_x1 - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4);
			code1 |= (uint32_t)(((dst_y1 >> 31) & 1) * 2);
			code1 |= (uint32_t)((((int32_t)((uint32_t)dst_y1 - (uint32_t)(dvp->Height + 1)) >> 31) & 1));
			code1 ^= 5u;
			if ((code0 & code1) != 0) {
				return (BOOL)(int32_t)(((uint32_t)dst_y1 - (uint32_t)(dvp->Height + 1)) & ~0xffu | (code0 & 0xffu));
			}
			if ((code0 | code1) != 0) {
				if ((code0 & 8u) != 0) {
					dst_x0 = 0;
					int32_t t = (int32_t)((0u - (uint32_t)dst_x) * (uint32_t)src_width);
					src_x0 = src_x + t / dst_width;
				}
				if ((code0 & 2u) != 0) {
					dst_y0 = 0;
					int32_t t = (int32_t)((0u - (uint32_t)dst_y) * (uint32_t)src_height);
					src_y0 = src_y + t / dst_height;
				}
				if ((code1 & 4u) != 0) {
					dst_x1 = dvp->Width;
					int32_t t = (int32_t)(((uint32_t)dvp->Width - (uint32_t)dst_x) * (uint32_t)src_width);
					src_x1 = src_x + t / dst_width;
				}
				if ((code1 & 1u) != 0) {
					dst_y1 = dvp->Height;
					int32_t t = (int32_t)(((uint32_t)dvp->Height - (uint32_t)dst_y) * (uint32_t)src_height);
					src_y1 = src_y + t / dst_height;
				}
			}
		}
		unsigned char *sbase = (unsigned char *)(uintptr_t)(unsigned int)svp->Offset;
		unsigned char *dbase = (unsigned char *)(uintptr_t)(unsigned int)dvp->Offset;
		uint32_t src_bpr = (uint32_t)(svp->XAdd + svp->Width + svp->Pitch);
		uint32_t dst_bpr = (uint32_t)(dvp->XAdd + dvp->Width + dvp->Pitch);
		src_win_width = (int)src_bpr;
		dst_win_width = (int)dst_bpr;
		unsigned char *srcp = sbase + (uint32_t)src_x0 + (uint32_t)src_y0 * src_bpr;
		unsigned char *dstp = dbase + (uint32_t)dst_x0 + (uint32_t)dst_y0 * dst_bpr;
		dy_intr = (int)((uint32_t)(src_height / dst_height) * src_bpr);
		dy_frac = src_height % dst_height;
		dy_acc = -dst_height;
		int32_t q = (int32_t)((uint32_t)src_width * 65536u) / dst_width;
		uint64_t step = (uint64_t)(uint32_t)q * 65536u;
		uint32_t step_lo = (uint32_t)q * 65536u;
		int32_t rows = dst_y1 - dst_y0;
		int32_t cols = dst_x1 - dst_x0;
		if (!(rows > 0)) return (BOOL)(int32_t)step_lo;
		if (!(cols > 0)) return (BOOL)(int32_t)step_lo;
		counter_y = rows;
		int mode = 0;
		if (trans != 0) mode = (remap != NULL) ? 3 : 2;
		else mode = (remap != NULL) ? 1 : 0;
		uint32_t eax_ret = ((mode == 1) || (mode == 3)) ? (uint32_t)(uintptr_t)remap : step_lo;
		unsigned char const *rm = (unsigned char const *)remap;
		for (int32_t ry = 0; ry != counter_y; ry++) {
			unsigned char *srow = srcp;
			unsigned char *drow = dstp;
			unsigned char *sp = srow;
			unsigned char *dp = drow;
			uint64_t acc = 0;
			for (int32_t cx = 0; cx != cols; cx++) {
				unsigned char v = *sp;
				acc += step;
				sp += (size_t)(acc / 4294967296u);
				acc &= 0xffffffffu;
				if (mode == 0) {
					*dp = v;
				} else if (mode == 1) {
					*dp = rm[v];
				} else if (mode == 2) {
					if (v != 0) *dp = v;
				} else {
					if (v != 0) *dp = rm[v];
				}
				dp++;
			}
			dstp = drow + dst_bpr;
			srcp = srow + (uint32_t)dy_intr;
			int32_t acc_y = dy_acc + dy_frac;
			if (acc_y > 0) {
				srcp += src_bpr;
				acc_y -= dst_height;
			}
			dy_acc = acc_y;
		}
		return (BOOL)(int32_t)eax_ret;
	}
	// CNC_RESPELL_END B5
}


#pragma warning (pop)




















unsigned int LastIconset = 0;
unsigned int StampPtr = 0;	//	DD	0	; Pointer to icon data.

unsigned int IsTrans = 0;	//		DD	0	; Pointer to transparent icon flag table.

unsigned int MapPtr = 0;	//		DD	0	; Pointer to icon map.
unsigned int IconWidth = 0;	//	DD	0	; Width of icon in pixels.
unsigned int IconHeight = 0;	//	DD	0	; Height of icon in pixels.
unsigned int IconSize = 0;		//	DD	0	; Number of bytes for each icon data.
unsigned int IconCount = 0;	//	DD	0	; Number of icons in the set.



#if (0)
LastIconset	DD	0	; Pointer to last iconset initialized.
StampPtr	DD	0	; Pointer to icon data.

IsTrans		DD	0	; Pointer to transparent icon flag table.

MapPtr		DD	0	; Pointer to icon map.
IconWidth	DD	0	; Width of icon in pixels.
IconHeight	DD	0	; Height of icon in pixels.
IconSize	DD	0	; Number of bytes for each icon data.
IconCount	DD	0	; Number of icons in the set.


GLOBAL C	Buffer_Draw_Stamp:near
GLOBAL C	Buffer_Draw_Stamp_Clip:near

; 256 color icon system.
#endif


/*
;***********************************************************
; INIT_STAMPS
;
; VOID cdecl Init_Stamps(VOID *icondata);
;
; This routine initializes the stamp data.
; Bounds Checking: NONE
;
;*
*/ 
extern "C" void __cdecl Init_Stamps(unsigned int icondata)
{

	// CNC_RESPELL_BEGIN B6
	{
		if (icondata == 0) return;
		if (LastIconset == icondata) return;
		LastIconset = icondata;
		IControl_Type *ctl = (IControl_Type *)(uintptr_t)icondata;
		IconCount = (uint32_t)(uint16_t)ctl->Count;
		IconWidth = (uint32_t)(uint16_t)ctl->Width;
		IconHeight = (uint32_t)(uint16_t)ctl->Height;
		IconSize = IconWidth * IconHeight;
		MapPtr = icondata + (uint32_t)ctl->Map;
		StampPtr = icondata + (uint32_t)ctl->Icons;
		IsTrans = icondata + (uint32_t)ctl->TransFlag;
	}
	// CNC_RESPELL_END B6
}


/*
;***********************************************************

;***********************************************************
; DRAW_STAMP
;
; VOID cdecl Buffer_Draw_Stamp(VOID *icondata, WORD icon, WORD x_pixel, WORD y_pixel, VOID *remap);
;
; This routine renders the icon at the given coordinate.
;
; The remap table is a 256 byte simple pixel translation table to use when
; drawing the icon.  Transparency check is performed AFTER the remap so it is possible to
; remap valid colors to be invisible (for special effect reasons).
; This routine is fastest when no remap table is passed in.
;*
*/

void __cdecl Buffer_Draw_Stamp(void const *this_object, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap)
{
	unsigned int	modulo = 0;
	unsigned int	iwidth = 0;
	unsigned char	doremap = 0;


/*
		PROC	Buffer_Draw_Stamp C near

		ARG	this_object:DWORD		; this is a member function
		ARG	icondata:DWORD		; Pointer to icondata.
		ARG	icon:DWORD		; Icon number to draw.
		ARG	x_pixel:DWORD		; X coordinate of icon.
		ARG	y_pixel:DWORD		; Y coordinate of icon.
		ARG	remap:DWORD 		; Remap table.

		LOCAL	modulo:DWORD		; Modulo to get to next row.
		LOCAL	iwidth:DWORD		; Icon width (here for speedy access).
		LOCAL	doremap:BYTE		; Should remapping occur?
*/
		
	// CNC_RESPELL_BEGIN B7
	{
		if (icondata == NULL) return;
		uint32_t icondata32 = (uint32_t)(uintptr_t)icondata;
		if (LastIconset != icondata32) Init_Stamps(icondata32);
		uint32_t iconv = (uint32_t)icon;
		if (MapPtr != 0) {
			unsigned char *mapp = (unsigned char *)(uintptr_t)MapPtr;
			iconv = (iconv & ~0xffu) | (uint32_t)mapp[iconv];
		}
		if (iconv >= IconCount) return;
		icon = (int)iconv;
		doremap = (remap != NULL) ? 1 : 0;
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		uint32_t bpr = (uint32_t)(vp->Width + vp->XAdd + vp->Pitch);
		unsigned char *dst = base + (int64_t)x_pixel + (int64_t)y_pixel * (int64_t)bpr;
		modulo = bpr - IconWidth;
		uint32_t rows = IconHeight;
		iwidth = IconWidth;
		unsigned char const *srcp = (unsigned char const *)(uintptr_t)StampPtr + iconv * IconSize;
		if (doremap != 0) {
			unsigned char const *rm = (unsigned char const *)remap;
			uint32_t r = rows;
			do {
				uint32_t c = iwidth;
				do {
					unsigned char v = rm[*srcp++];
					if (v != 0) *dst = v;
					dst++;
				} while (--c != 0);
				dst += modulo;
			} while (--r != 0);
		} else if (*(unsigned char const *)(uintptr_t)(IsTrans + iconv) == 0) {
			uint32_t groups = rows / 4u;
			uint32_t rowbytes = (iwidth / 4u) * 4u;
			uint32_t g = groups;
			do {
				for (int k = 0; k != 4; k++) {
					memcpy(dst, srcp, rowbytes);
					dst += rowbytes + modulo;
					srcp += rowbytes;
				}
			} while (--g != 0);
		} else {
			uint32_t r = rows;
			do {
				uint32_t c = iwidth;
				do {
					unsigned char v = *srcp++;
					if (v != 0) *dst = v;
					dst++;
				} while (--c != 0);
				dst += modulo;
			} while (--r != 0);
		}
	}
	// CNC_RESPELL_END B7
}




/*
;***********************************************************
; DRAW_STAMP_CLIP
;
; VOID cdecl MCGA_Draw_Stamp_Clip(VOID *icondata, WORD icon, WORD x_pixel, WORD y_pixel, VOID *remap, LONG min_x, LONG min_y, LONG max_x, LONG max_y);
;
; This routine renders the icon at the given coordinate.
;
; The remap table is a 256 byte simple pixel translation table to use when
; drawing the icon.  Transparency check is performed AFTER the remap so it is possible to
; remap valid colors to be invisible (for special effect reasons).
; This routine is fastest when no remap table is passed in.
;*
*/	
void __cdecl Buffer_Draw_Stamp_Clip(void const *this_object, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap, int min_x, int min_y, int max_x, int max_y)
{
	
	
	unsigned int	modulo = 0;
	unsigned int	iwidth = 0;
	unsigned int	skip = 0;
	unsigned char	doremap = 0;
	
		
/*		
	ARG	this_object:DWORD	; this is a member function
	ARG	icondata:DWORD		; Pointer to icondata.
	ARG	icon:DWORD		; Icon number to draw.
	ARG	x_pixel:DWORD		; X coordinate of icon.
	ARG	y_pixel:DWORD		; Y coordinate of icon.
	ARG	remap:DWORD 		; Remap table.
	ARG	min_x:DWORD		; Clipping rectangle boundary
	ARG	min_y:DWORD		; Clipping rectangle boundary
	ARG	max_x:DWORD		; Clipping rectangle boundary
	ARG	max_y:DWORD		; Clipping rectangle boundary

	LOCAL	modulo:DWORD		; Modulo to get to next row.
	LOCAL	iwidth:DWORD		; Icon width (here for speedy access).
	LOCAL	skip:DWORD		; amount to skip per row of icon data
	LOCAL	doremap:BYTE		; Should remapping occur?
*/
	// CNC_RESPELL_BEGIN B8
	{
		if (icondata == NULL) return;
		uint32_t icondata32 = (uint32_t)(uintptr_t)icondata;
		if (LastIconset != icondata32) Init_Stamps(icondata32);
		uint32_t iconv = (uint32_t)icon;
		if (MapPtr != 0) {
			unsigned char *mapp = (unsigned char *)(uintptr_t)MapPtr;
			iconv = (iconv & ~0xffu) | (uint32_t)mapp[iconv];
		}
		if (iconv >= IconCount) return;
		icon = (int)iconv;
		iwidth = IconWidth;
		uint32_t rows = IconHeight;
		unsigned char const *srcp = (unsigned char const *)(uintptr_t)StampPtr + iconv * IconSize;
		int32_t xp = (int32_t)((uint32_t)x_pixel + (uint32_t)min_x);
		int32_t yp = (int32_t)((uint32_t)y_pixel + (uint32_t)min_y);
		int32_t maxx = (int32_t)((uint32_t)max_x + (uint32_t)min_x);
		int32_t maxy = (int32_t)((uint32_t)max_y + (uint32_t)min_y);
		if (xp >= maxx) return;
		if (yp >= maxy) return;
		if (!((int32_t)((uint32_t)yp + IconHeight) > min_y)) return;
		if (!((int32_t)((uint32_t)xp + IconWidth) > min_x)) return;
		if (!(xp >= min_x)) {
			uint32_t d = (uint32_t)(min_x - xp);
			srcp += d;
			iwidth -= d;
			xp = min_x;
		}
		skip = IconWidth - iwidth;
		if ((int32_t)((uint32_t)xp + iwidth) > maxx) {
			uint32_t oldw = iwidth;
			iwidth = (uint32_t)(maxx - xp);
			skip += oldw - iwidth;
		}
		if (!(yp >= min_y)) {
			uint32_t d = (uint32_t)(min_y - yp);
			rows -= d;
			srcp += d * IconWidth;
			yp = min_y;
		}
		if ((int32_t)((uint32_t)yp + rows) > maxy) {
			rows = (uint32_t)(maxy - yp);
		}
		doremap = (remap != NULL) ? 1 : 0;
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		uint32_t bpr = (uint32_t)(vp->Width + vp->XAdd + vp->Pitch);
		unsigned char *dst = base + (int64_t)xp + (int64_t)yp * (int64_t)bpr;
		modulo = bpr - iwidth;
		if (doremap != 0) {
			unsigned char const *rm = (unsigned char const *)remap;
			uint32_t r = rows;
			do {
				uint32_t c = iwidth;
				do {
					unsigned char v = rm[*srcp++];
					if (v != 0) *dst = v;
					dst++;
				} while (--c != 0);
				dst += modulo;
				srcp += skip;
			} while (--r != 0);
		} else if (*(unsigned char const *)(uintptr_t)(IsTrans + iconv) == 0) {
			uint32_t r = rows;
			do {
				memcpy(dst, srcp, iwidth);
				dst += iwidth + modulo;
				srcp += iwidth + skip;
			} while (--r != 0);
		} else {
			uint32_t r = rows;
			do {
				uint32_t c = iwidth;
				do {
					unsigned char v = *srcp++;
					if (v != 0) *dst = v;
					dst++;
				} while (--c != 0);
				dst += modulo;
				srcp += skip;
			} while (--r != 0);
		}
	}
	// CNC_RESPELL_END B8
}















	 VOID __cdecl Buffer_Draw_Line(void *thisptr, int sx, int sy, int dx, int dy, unsigned char color);
	 VOID __cdecl Buffer_Fill_Rect(void *thisptr, int sx, int sy, int dx, int dy, unsigned char color);
	 VOID __cdecl Buffer_Remap(void * thisptr, int sx, int sy, int width, int height, void *remap);
	 VOID __cdecl Buffer_Fill_Quad(void * thisptr, VOID *span_buff, int x0, int y0, int x1, int y1,
							 	int x2, int y2, int x3, int y3, int color);
	 void __cdecl Buffer_Draw_Stamp(void const *thisptr, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap);
	 void __cdecl Buffer_Draw_Stamp_Clip(void const *thisptr, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap, int ,int,int,int);
	 void * __cdecl Get_Font_Palette_Ptr ( void );


/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood 32 bit Library                  *
;*                                                                         *
;*                    File Name : REMAP.ASM                                *
;*                                                                         *
;*                   Programmer : Phil W. Gorrow                           *
;*                                                                         *
;*                   Start Date : July 1, 1994                             *
;*                                                                         *
;*                  Last Update : July 1, 1994   [PWG]                     *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *
*/


VOID __cdecl Buffer_Remap(void * this_object, int sx, int sy, int width, int height, void *remap)
{
/*
	PROC	Buffer_Remap C NEAR
	USES	eax,ebx,ecx,edx,esi,edi

	;*===================================================================
	;* Define the arguements that our function takes.
	;*===================================================================
	ARG	this_object:DWORD
	ARG	x0_pixel:DWORD
	ARG	y0_pixel:DWORD
	ARG	region_width:DWORD
	ARG	region_height:DWORD
	ARG	remap	:DWORD

	;*===================================================================
	; Define some locals so that we can handle things quickly
	;*===================================================================
	local	x1_pixel  : DWORD
	local	y1_pixel  : DWORD
	local	win_width : dword
	local	counter_x : dword
*/

	unsigned int x0_pixel = (unsigned int) sx;
	unsigned int y0_pixel = (unsigned int) sy;
	unsigned int region_width = (unsigned int) width;
	unsigned int region_height = (unsigned int) height;

	unsigned int x1_pixel = 0;
	unsigned int y1_pixel = 0;
	unsigned int win_width = 0;
	unsigned int counter_x = 0;

	// CNC_RESPELL_BEGIN B9
	{
		if (remap == NULL) return;
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		x1_pixel = x0_pixel + region_width;
		y1_pixel = y0_pixel + region_height;
		uint32_t code0 = 0;
		uint32_t code1 = 0;
		code0 = (uint32_t)(((int32_t)x0_pixel >> 31) & 1) * 8u;
		code0 |= (uint32_t)(((int32_t)(x0_pixel - (uint32_t)(vp->Width + 1)) >> 31) & 1) * 4u;
		code0 |= (uint32_t)(((int32_t)y0_pixel >> 31) & 1) * 2u;
		code0 |= (uint32_t)(((int32_t)(y0_pixel - (uint32_t)(vp->Height + 1)) >> 31) & 1);
		code0 ^= 5u;
		code1 = (uint32_t)(((int32_t)x1_pixel >> 31) & 1) * 8u;
		code1 |= (uint32_t)(((int32_t)(x1_pixel - (uint32_t)(vp->Width + 1)) >> 31) & 1) * 4u;
		code1 |= (uint32_t)(((int32_t)y1_pixel >> 31) & 1) * 2u;
		code1 |= (uint32_t)(((int32_t)(y1_pixel - (uint32_t)(vp->Height + 1)) >> 31) & 1);
		code1 ^= 5u;
		if ((code0 & code1) != 0) return;
		if ((code0 | code1) != 0) {
			if ((code0 & 8u) != 0) x0_pixel = 0;
			if ((code0 & 2u) != 0) y0_pixel = 0;
			if ((code1 & 4u) != 0) x1_pixel = (uint32_t)vp->Width;
			if ((code1 & 1u) != 0) y1_pixel = (uint32_t)vp->Height;
		}
		uint32_t bpr = (uint32_t)(vp->XAdd + vp->Width + vp->Pitch);
		int32_t w = (int32_t)(x1_pixel - x0_pixel);
		if (!(w > 0)) return;
		int32_t h = (int32_t)(y1_pixel - y0_pixel);
		if (!(h > 0)) return;
		unsigned char *dst = base + x0_pixel + y0_pixel * bpr;
		unsigned char const *rm = (unsigned char const *)remap;
		for (int32_t r = 0; r != h; r++) {
			unsigned char *row = dst;
			for (int32_t c = 0; c != w; c++) {
				row[c] = rm[row[c]];
			}
			dst += bpr;
		}
	}
	// CNC_RESPELL_END B9
}















/*
; **************************************************************************
; **   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   *
; **************************************************************************
; *                                                                        *
; *                 Project Name : WSA Support routines			   *
; *                                                                        *
; *                    File Name : XORDELTA.ASM                            *
; *                                                                        *
; *                   Programmer : Scott K. Bowen			   *
; *                                                                        *
; *                  Last Update :May 23, 1994   [SKB]                     *
; *                                                                        *
; *------------------------------------------------------------------------*
; * Functions:                                                             *
;*   Apply_XOR_Delta -- Apply XOR delta data to a buffer.                  *
;*   Apply_XOR_Delta_To_Page_Or_Viewport -- Calls the copy or the XOR funti*
;*   Copy_Delta_buffer -- Copies XOR Delta Data to a section of a page.    *
;*   XOR_Delta_Buffer -- Xor's the data in a XOR Delta format to a page.   *
; * - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -*

IDEAL
P386
MODEL USE32 FLAT
*/


/*
LOCALS ??

; These are used to call Apply_XOR_Delta_To_Page_Or_Viewport() to setup flags parameter.  If
; These change, make sure and change their values in wsa.cpp.
DO_XOR		equ	0
DO_COPY		equ	1
TO_VIEWPORT	equ	0
TO_PAGE		equ	2

;
; Routines defined in this module
;
;
; UWORD Apply_XOR_Delta(UWORD page_seg, BYTE *delta_ptr);
; PUBLIC Apply_XOR_Delta_To_Page_Or_Viewport(UWORD page_seg, BYTE *delta_ptr, WORD width, WORD copy)
;
;	PROC	C XOR_Delta_Buffer
;	PROC	C Copy_Delta_Buffer
;

GLOBAL 	C Apply_XOR_Delta:NEAR
GLOBAL 	C Apply_XOR_Delta_To_Page_Or_Viewport:NEAR
*/

#define DO_XOR			0
#define DO_COPY		1
#define TO_VIEWPORT	0
#define TO_PAGE		2

void __cdecl XOR_Delta_Buffer(int nextrow);
void __cdecl Copy_Delta_Buffer(int nextrow);


/*
;***************************************************************************
;* APPLY_XOR_DELTA -- Apply XOR delta data to a linear buffer.             *
;*   AN example of this in C is at the botton of the file commented out.   *
;*                                                                         *
;* INPUT:  BYTE *target - destination buffer.                              *
;*         BYTE *delta - xor data to be delta uncompress.                  *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   05/23/1994 SKB : Created.                                             *
;*=========================================================================*
*/
unsigned int __cdecl Apply_XOR_Delta(char *target, char *delta)
{
/* 
PROC	Apply_XOR_Delta C near
	USES 	ebx,ecx,edx,edi,esi
	ARG	target:DWORD 		; pointers.
	ARG	delta:DWORD		; pointers.
*/
	
	// CNC_RESPELL_BEGIN B10
	{
		unsigned char *dst = (unsigned char *)target;
		unsigned char const *src = (unsigned char const *)delta;
		for (;;) {
			uint32_t op = *src++;
			if (op == 0) {
				uint32_t count = (uint32_t)*src++;
				unsigned char val = *src++;
				do {
					*dst++ ^= val;
				} while (--count != 0);
			} else if ((int8_t)op > 0) {
				uint32_t count = op;
				do {
					*dst++ ^= *src++;
				} while (--count != 0);
			} else {
				uint32_t eax = op - 0x80u;
				if (eax != 0) {
					dst += eax;
					continue;
				}
				uint32_t word = (uint32_t)src[0] + (uint32_t)src[1] * 256u;
				src += 2;
				if ((int16_t)word > 0) {
					dst += word;
					continue;
				}
				if (word == 0) break;
				eax = word - 0x8000u;
				if ((eax & 0x4000u) == 0) {
					uint32_t count = eax;
					do {
						*dst++ ^= *src++;
					} while (--count != 0);
				} else {
					eax -= 0x4000u;
					uint32_t count = eax;
					unsigned char val = *src++;
					do {
						*dst++ ^= val;
					} while (--count != 0);
				}
			}
		}
		return 0;
	}
	// CNC_RESPELL_END B10
}


/*
;----------------------------------------------------------------------------

;***************************************************************************
;* APPLY_XOR_DELTA_To_Page_Or_Viewport -- Calls the copy or the XOR funtion.           *
;*                                                                         *
;*									   *
;* 	This funtion is call to either xor or copy XOR_Delta data onto a   *
;*	page instead of a buffer.  The routine will set up the registers   *
;*	need for the actual routines that will perform the copy or xor.	   *
;*									   *
;*	The registers are setup as follows :				   *
;*		es:edi - destination segment:offset onto page.		   *
;*		ds:esi - source buffer segment:offset of delta data.	   *
;*		dx,cx,ax - are all zeroed out before entry.		   *
;*                                                                         *
;* INPUT:                                                                  *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   03/09/1992  SB : Created.                                             *
;*=========================================================================*
*/

// Register-convention plumbing for the XOR/Copy_Delta_Buffer chain: the
// shipped B11 loads edi/esi/ebx and calls B12/B13, whose C signatures
// carry none of that state. B11 stores the registers here; B12/B13 read
// them. Only B11 calls B12/B13 in the shipped file.
static unsigned char *cnc_delta_dst;
static unsigned char const *cnc_delta_src;
static int cnc_delta_width;
void __cdecl Apply_XOR_Delta_To_Page_Or_Viewport(void *target, void *delta, int width, int nextrow, int copy)
{
	/*
	USES 	ebx,ecx,edx,edi,esi
	ARG	target:DWORD		; pointer to the destination buffer.
	ARG	delta:DWORD		; pointer to the delta buffer.
	ARG	width:DWORD		; width of animation.
	ARG	nextrow:DWORD		; Page/Buffer width - anim width.
	ARG	copy:DWORD		; should it be copied or xor'd?
	*/
	
	// CNC_RESPELL_BEGIN B11
	{
		cnc_delta_dst = (unsigned char *)target;
		cnc_delta_src = (unsigned char const *)delta;
		cnc_delta_width = width;
		if (copy == DO_XOR) {
			XOR_Delta_Buffer(nextrow);
		} else {
			Copy_Delta_Buffer(nextrow);
		}
	}
	// CNC_RESPELL_END B11
}


/*
;----------------------------------------------------------------------------


;***************************************************************************
;* XOR_DELTA_BUFFER -- Xor's the data in a XOR Delta format to a page.     *
;*	This will only work right if the page has the previous data on it. *
;*	This function should only be called by XOR_Delta_Buffer_To_Page_Or_Viewport.   *
;*      The registers must be setup as follows :                           *
;*                                                                         *
;* INPUT:                                                                  *
;*	es:edi - destination segment:offset onto page.		 	   *
;*	ds:esi - source buffer segment:offset of delta data.	 	   *
;*	edx,ecx,eax - are all zeroed out before entry.		 	   *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   03/09/1992  SB : Created.                                             *
;*=========================================================================*
*/
void __cdecl XOR_Delta_Buffer(int nextrow)
{
	/*		  
	ARG	nextrow:DWORD
	*/
	
	// CNC_RESPELL_BEGIN B12
	{
		unsigned char *dst = cnc_delta_dst;
		unsigned char const *src = cnc_delta_src;
		uint32_t col = 0;
		uint32_t width = (uint32_t)cnc_delta_width;
		for (;;) {
			uint32_t op = *src++;
			if (op == 0) {
				uint32_t count = (uint32_t)*src++;
				unsigned char val = *src++;
				do {
					*dst ^= val;
					col++;
					dst++;
					if (col == width) {
						dst -= col;
						col = 0;
						dst += (uint32_t)nextrow;
					}
				} while (--count != 0);
			} else if ((int8_t)op > 0) {
				uint32_t count = op;
				do {
					unsigned char val = *src++;
					*dst ^= val;
					col++;
					dst++;
					if (col == width) {
						dst -= col;
						col = 0;
						dst += (uint32_t)nextrow;
					}
				} while (--count != 0);
			} else {
				uint32_t eax = op - 0x80u;
				if (eax != 0) {
					dst -= col;
					col += eax;
					while (col >= width) {
						col -= width;
						dst += (uint32_t)nextrow;
					}
					dst += col;
					continue;
				}
				uint32_t word = (uint32_t)src[0] + (uint32_t)src[1] * 256u;
				src += 2;
				if ((int16_t)word > 0) {
					dst -= col;
					col += word;
					while (col >= width) {
						col -= width;
						dst += (uint32_t)nextrow;
					}
					dst += col;
					continue;
				}
				if (word == 0) break;
				eax = word - 0x8000u;
				if ((eax & 0x4000u) == 0) {
					uint32_t count = eax;
					do {
						unsigned char val = *src++;
						*dst ^= val;
						col++;
						dst++;
						if (col == width) {
							dst -= col;
							col = 0;
							dst += (uint32_t)nextrow;
						}
					} while (--count != 0);
				} else {
					eax -= 0x4000u;
					uint32_t count = eax;
					unsigned char val = *src++;
					do {
						*dst ^= val;
						col++;
						dst++;
						if (col == width) {
							dst -= col;
							col = 0;
							dst += (uint32_t)nextrow;
						}
					} while (--count != 0);
				}
			}
		}
	}
	// CNC_RESPELL_END B12
}


/*
;----------------------------------------------------------------------------


;***************************************************************************
;* COPY_DELTA_BUFFER -- Copies XOR Delta Data to a section of a page.      *
;*	This function should only be called by XOR_Delta_Buffer_To_Page_Or_Viewport.   *
;*      The registers must be setup as follows :                           *
;*                                                                         *
;* INPUT:                                                                  *
;*	es:edi - destination segment:offset onto page.		 	   *
;*	ds:esi - source buffer segment:offset of delta data.	 	   *
;*	dx,cx,ax - are all zeroed out before entry.		 	   *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   03/09/1992  SB : Created.                                             *
;*=========================================================================*
*/
void __cdecl Copy_Delta_Buffer(int nextrow)
{
	/*		  
	ARG	nextrow:DWORD
	*/
	
	// CNC_RESPELL_BEGIN B13
	{
		unsigned char *dst = cnc_delta_dst;
		unsigned char const *src = cnc_delta_src;
		uint32_t col = 0;
		uint32_t width = (uint32_t)cnc_delta_width;
		for (;;) {
			uint32_t op = *src++;
			if (op == 0) {
				uint32_t count = (uint32_t)*src++;
				unsigned char val = *src++;
				do {
					*dst = val;
					col++;
					dst++;
					if (col == width) {
						dst -= col;
						col = 0;
						dst += (uint32_t)nextrow;
					}
				} while (--count != 0);
			} else if ((int8_t)op > 0) {
				uint32_t count = op;
				do {
					unsigned char val = *src++;
					*dst = val;
					col++;
					dst++;
					if (col == width) {
						dst -= col;
						col = 0;
						dst += (uint32_t)nextrow;
					}
				} while (--count != 0);
			} else {
				uint32_t eax = op - 0x80u;
				if (eax != 0) {
					dst -= col;
					col += eax;
					while (col >= width) {
						col -= width;
						dst += (uint32_t)nextrow;
					}
					dst += col;
					continue;
				}
				uint32_t word = (uint32_t)src[0] + (uint32_t)src[1] * 256u;
				src += 2;
				if ((int16_t)word > 0) {
					dst -= col;
					col += word;
					while (col >= width) {
						col -= width;
						dst += (uint32_t)nextrow;
					}
					dst += col;
					continue;
				}
				if (word == 0) break;
				eax = word - 0x8000u;
				if ((eax & 0x4000u) == 0) {
					uint32_t count = eax;
					do {
						unsigned char val = *src++;
						*dst = val;
						col++;
						dst++;
						if (col == width) {
							dst -= col;
							col = 0;
							dst += (uint32_t)nextrow;
						}
					} while (--count != 0);
				} else {
					eax -= 0x4000u;
					uint32_t count = eax;
					unsigned char val = *src++;
					do {
						*dst = val;
						col++;
						dst++;
						if (col == width) {
							dst -= col;
							col = 0;
							dst += (uint32_t)nextrow;
						}
					} while (--count != 0);
				}
			}
		}
	}
	// CNC_RESPELL_END B13
}
/*
;----------------------------------------------------------------------------
*/






















/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D    S T U D I O S        **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood Library                         *
;*                                                                         *
;*                    File Name : FADING.ASM                               *
;*                                                                         *
;*                   Programmer : Joe L. Bostic                            *
;*                                                                         *
;*                   Start Date : August 20, 1993                          *
;*                                                                         *
;*                  Last Update : August 20, 1993   [JLB]                  *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

GLOBAL	C Build_Fading_Table	:NEAR

	CODESEG

;***********************************************************
; BUILD_FADING_TABLE
;
; void *Build_Fading_Table(void *palette, void *dest, long int color, long int frac);
;
; This routine will create the fading effect table used to coerce colors
; from toward a common value.  This table is used when Fading_Effect is
; active.
;
; Bounds Checking: None
;*
*/
void * __cdecl Build_Fading_Table(void const *palette, void const *dest, cnc_long color, cnc_long frac)
{
	/*
	PROC	Build_Fading_Table C near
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
	*/
	
	int matchvalue = 0;	//:DWORD	; Last recorded match value.
	unsigned char targetred = 0;		//BYTE		; Target gun red.
	unsigned char targetgreen = 0;	//BYTE		; Target gun green.
	unsigned char targetblue = 0;		//BYTE		; Target gun blue.
	unsigned char idealred = 0;		//BYTE	
	unsigned char idealgreen = 0;		//BYTE	
	unsigned char idealblue = 0;		//BYTE	
	unsigned char matchcolor = 0;		//:BYTE		; Tentative match color.
	
	// CNC_RESPELL_BEGIN B14
	{
		if (palette == NULL || dest == NULL) return (void *)dest;
		uint32_t fracv = (uint32_t)frac;
		if (fracv >= 0x100u) fracv = 0xffu;
		unsigned char const *pal = (unsigned char const *)palette;
		unsigned char *dst = (unsigned char *)dest;
		unsigned char const *tgt = pal + 3u * (uint32_t)color;
		targetred = tgt[0];
		targetgreen = tgt[1];
		targetblue = tgt[2];
		dst[0] = 0;
		unsigned char *outp = dst + 1;
		int32_t half = (int32_t)(fracv / 2u);
		for (int idx = 1; idx != 256; idx++) {
			unsigned char const *src = pal + 3u * (uint32_t)idx;
			{
				int32_t d = (int32_t)(int8_t)(unsigned char)(src[0] - targetred);
				uint16_t ax = (uint16_t)(d * half);
				ax = (uint16_t)(ax * 2u);
				idealred = (unsigned char)(src[0] - (ax / 256u));
			}
			{
				int32_t d = (int32_t)(int8_t)(unsigned char)(src[1] - targetgreen);
				uint16_t ax = (uint16_t)(d * half);
				ax = (uint16_t)(ax * 2u);
				idealgreen = (unsigned char)(src[1] - (ax / 256u));
			}
			{
				int32_t d = (int32_t)(int8_t)(unsigned char)(src[2] - targetblue);
				uint16_t ax = (uint16_t)(d * half);
				ax = (uint16_t)(ax * 2u);
				idealblue = (unsigned char)(src[2] - (ax / 256u));
			}
			matchcolor = (unsigned char)color;
			matchvalue = -1;
			for (int bh = 1; bh != 256; bh++) {
				if (bh == idx) continue;
				unsigned char const *entry = pal + 3u * (uint32_t)bh;
				uint32_t edx = 0;
				{
					int32_t dr = (int32_t)(int8_t)(unsigned char)(entry[0] - idealred);
					edx += (uint32_t)(dr * dr);
				}
				{
					int32_t dg = (int32_t)(int8_t)(unsigned char)(entry[1] - idealgreen);
					edx += (uint32_t)(dg * dg);
				}
				{
					int32_t db = (int32_t)(int8_t)(unsigned char)(entry[2] - idealblue);
					edx += (uint32_t)(db * db);
				}
				if (edx == 0) {
					matchcolor = (unsigned char)bh;
					break;
				}
				if (!(edx > (uint32_t)matchvalue)) {
					matchvalue = (int)edx;
					matchcolor = (unsigned char)bh;
				}
			}
			*outp++ = matchcolor;
		}
		return (void *)dest;
	}
	// CNC_RESPELL_END B14
}
























/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood Library                         *
;*                                                                         *
;*                    File Name : PAL.ASM                                  *
;*                                                                         *
;*                   Programmer : Joe L. Bostic                            *
;*                                                                         *
;*                   Start Date : May 30, 1992                             *
;*                                                                         *
;*                  Last Update : April 27, 1994   [BR]                    *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   Set_Palette_Range -- Sets changed values in the palette.              *
;*   Bump_Color -- adjusts specified color in specified palette            *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *
;********************** Model & Processor Directives ************************
IDEAL
P386
MODEL USE32 FLAT


;include "keyboard.inc"
FALSE = 0
TRUE  = 1

;****************************** Declarations ********************************
GLOBAL 		C Set_Palette_Range:NEAR
GLOBAL 		C Bump_Color:NEAR
GLOBAL  	C CurrentPalette:BYTE:768
GLOBAL		C PaletteTable:byte:1024


;********************************** Data ************************************
LOCALS ??

	DATASEG

CurrentPalette	DB	768 DUP(255)	; copy of current values of DAC regs
PaletteTable	DB	1024 DUP(0)

IFNDEF LIB_EXTERNS_RESOLVED
VertBlank	DW	0		; !!!! this should go away
ENDIF


;********************************** Code ************************************
	CODESEG
*/

extern "C" unsigned char CurrentPalette[768] = {255};	//	DB	768 DUP(255)	; copy of current values of DAC regs
extern "C" unsigned char PaletteTable[1024] = {0};		//	DB	1024 DUP(0)


/*
;***************************************************************************
;* SET_PALETTE_RANGE -- Sets a palette range to the new pal                *
;*                                                                         *
;* INPUT:                                                                  *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* PROTO:                                                                  *
;*                                                                         *
;* WARNINGS:	This routine is optimized for changing a small number of   *
;*		colors in the palette.
;*                                                                         *
;* HISTORY:                                                                *
;*   03/07/1995 PWG : Created.                                             *
;*=========================================================================*
*/
void __cdecl Set_Palette_Range(void *palette)
{
	memcpy(CurrentPalette, palette, 768);
	Set_DD_Palette(palette);

	/*
	PROC	Set_Palette_Range C NEAR
	ARG	palette:DWORD

	GLOBAL	Set_DD_Palette_:near
	GLOBAL	Wait_Vert_Blank_:near
	
	pushad
	mov	esi,[palette]
	mov	ecx,768/4
	mov	edi,offset CurrentPalette
	cld
	rep	movsd
	;call	Wait_Vert_Blank_
	mov	eax,[palette]
	push	eax
	call	Set_DD_Palette_
	pop	eax
	popad
	ret
	*/
}


/*
;***************************************************************************
;* Bump_Color -- adjusts specified color in specified palette              *
;*                                                                         *
;* INPUT:                                                                  *
;*	VOID *palette	- palette to modify				   *
;*	WORD changable	- color # to change				   *
;*	WORD target	- color to bend toward				   *
;*                                                                         *
;* OUTPUT:                                                                 *
;*                                                                         *
;* WARNINGS:                                                               *
;*                                                                         *
;* HISTORY:                                                                *
;*   04/27/1994 BR : Converted to 32-bit.                                  *
;*=========================================================================*
; BOOL cdecl Bump_Color(VOID *palette, WORD changable, WORD target);
*/ 
BOOL __cdecl Bump_Color(void *pal, int color, int desired)
{
	/*		  
PROC Bump_Color C NEAR
	USES ebx,ecx,edi,esi
	ARG	pal:DWORD, color:WORD, desired:WORD
	LOCAL	changed:WORD		; Has palette changed?
	 */ 
	
	short short_color = (short) color;
	short short_desired = (short) desired;
	bool changed = false;
	
	// CNC_RESPELL_BEGIN B15
	{
		unsigned char *palb = (unsigned char *)pal;
		unsigned char *cur = palb + 3u * (uint32_t)(uint16_t)short_color;
		unsigned char *tgt = palb + 3u * (uint32_t)(uint16_t)short_desired;
		for (int i = 0; i != 3; i++) {
			unsigned char al = tgt[i];
			unsigned char diff = (unsigned char)(al - cur[i]);
			if (diff == 0) continue;
			changed = true;
			if (al >= cur[i]) {
				cur[i] = (unsigned char)(cur[i] + 1);
			} else {
				cur[i] = (unsigned char)(cur[i] - 1);
			}
		}
		return changed ? TRUE : FALSE;
	}
	// CNC_RESPELL_END B15
}















/*
;***************************************************************************
;**     C O N F I D E N T I A L --- W E S T W O O D   S T U D I O S       **
;***************************************************************************
;*                                                                         *
;*                 Project Name : GraphicViewPortClass			   *
;*                                                                         *
;*                    File Name : PUTPIXEL.ASM                             *
;*                                                                         *
;*                   Programmer : Phil Gorrow				   *
;*                                                                         *
;*                   Start Date : June 7, 1994				   *
;*                                                                         *
;*                  Last Update : June 8, 1994   [PWG]                     *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   VVPC::Put_Pixel -- Puts a pixel on a virtual viewport                 *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

INCLUDE ".\drawbuff.inc"
INCLUDE ".\gbuffer.inc"


CODESEG
*/

/*
;***************************************************************************
;* VVPC::PUT_PIXEL -- Puts a pixel on a virtual viewport                   *
;*                                                                         *
;* INPUT:	WORD the x position for the pixel relative to the upper    *
;*			left corner of the viewport			   *
;*		WORD the y pos for the pixel relative to the upper left	   *
;*			corner of the viewport				   *
;*		UBYTE the color of the pixel to write			   *
;*                                                                         *
;* OUTPUT:      none                                                       *
;*                                                                         *
;* WARNING:	If pixel is to be placed outside of the viewport then	   *
;*		this routine will abort.				   *
;*									   *
;* HISTORY:                                                                *
;*   06/08/1994 PWG : Created.                                             *
;*=========================================================================*
	PROC	Buffer_Put_Pixel C near
	USES	eax,ebx,ecx,edx,edi
*/

void __cdecl Buffer_Put_Pixel(void * this_object, int x_pixel, int y_pixel, unsigned char color)
{
			  
	/*
	ARG    	this_object:DWORD				; this is a member function
	ARG	x_pixel:DWORD				; x position of pixel to set
	ARG	y_pixel:DWORD				; y position of pixel to set
	ARG    	color:BYTE				; what color should we clear to
	*/
	
	// CNC_RESPELL_BEGIN B16
	{
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		if ((uint32_t)x_pixel >= (uint32_t)vp->Width) return;
		if ((uint32_t)y_pixel >= (uint32_t)vp->Height) return;
		uint32_t bpr = (uint32_t)(vp->Width + vp->XAdd + vp->Pitch);
		unsigned char *p = base + (int64_t)x_pixel + (int64_t)y_pixel * (int64_t)bpr;
		*p = (unsigned char)color;
	}
	// CNC_RESPELL_END B16
}








/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Support Library                          *
;*                                                                         *
;*                    File Name : cliprect.asm                             *
;*                                                                         *
;*                   Programmer : Julio R Jerez                            *
;*                                                                         *
;*                   Start Date : Mar, 2 1995                              *
;*                                                                         *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;* int Clip_Rect ( int * x , int * y , int * dw , int * dh , 		   *
;*	       	   int width , int height ) ;          			   *
;* int Confine_Rect ( int * x , int * y , int * dw , int * dh , 	   *
;*	       	      int width , int height ) ;          		   *
;*									   *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *


IDEAL
P386
MODEL USE32 FLAT

GLOBAL	 C Clip_Rect	:NEAR
GLOBAL	 C Confine_Rect	:NEAR

CODESEG

;***************************************************************************
;* Clip_Rect -- clip a given rectangle against a given window		   *
;*                                                                         *
;* INPUT:   &x , &y , &w , &h  -> Pointer to rectangle being clipped       *
;*          width , height     -> dimension of clipping window             *
;*                                                                         *
;* OUTPUT: a) Zero if the rectangle is totally contained by the 	   *
;*	      clipping window.						   *
;*	   b) A negative value if the rectangle is totally outside the     *
;*            the clipping window					   *
;*	   c) A positive value if the rectangle	was clipped against the	   *
;*	      clipping window, also the values pointed by x, y, w, h will  *
;*	      be modified to new clipped values	 			   *
;*									   *
;*   05/03/1995 JRJ : added comment                                        *
;*=========================================================================*
; int Clip_Rect (int* x, int* y, int* dw, int* dh, int width, int height);          			   *
*/

extern "C" int __cdecl Clip_Rect ( int * x , int * y , int * w , int * h , int width , int height )
{		

/*
	PROC	Clip_Rect C near
	uses	ebx,ecx,edx,esi,edi
	arg	x:dword
	arg	y:dword
	arg	w:dword
	arg	h:dword
	arg	width:dword
	arg	height:dword
*/

	// CNC_RESPELL_BEGIN B17
	{
		int32_t x0 = *x;
		int32_t y0 = *y;
		int32_t x1 = (int32_t)((uint32_t)x0 + (uint32_t)*w);
		int32_t y1 = (int32_t)((uint32_t)y0 + (uint32_t)*h);
		uint32_t code0 = 0;
		uint32_t code1 = 0;
		code0 = (uint32_t)(((x0 >> 31) & 1) * 8);
		code0 |= (uint32_t)((((int32_t)((uint32_t)x0 - (uint32_t)(width + 1)) >> 31) & 1) * 4);
		code0 |= (uint32_t)(((y0 >> 31) & 1) * 2);
		code0 |= (uint32_t)(((int32_t)((uint32_t)y0 - (uint32_t)(height + 1)) >> 31) & 1);
		code0 ^= 5u;
		code1 = (uint32_t)(((x1 >> 31) & 1) * 8);
		code1 |= (uint32_t)((((int32_t)((uint32_t)x1 - (uint32_t)(width + 1)) >> 31) & 1) * 4);
		code1 |= (uint32_t)(((y1 >> 31) & 1) * 2);
		code1 |= (uint32_t)(((int32_t)((uint32_t)y1 - (uint32_t)(height + 1)) >> 31) & 1);
		code1 ^= 5u;
		if ((code0 & code1) != 0) return -1;
		if ((code0 | code1) == 0) return 0;
		if ((code0 & 8u) != 0) {
			*w = (int)((uint32_t)*w + (uint32_t)x0);
			*x = 0;
		}
		if ((code0 & 2u) != 0) {
			*h = (int)((uint32_t)*h + (uint32_t)y0);
			*y = 0;
		}
		if ((code1 & 4u) != 0) {
			*w = width - *x;
			if (!(*w > 0)) return -1;
		}
		if ((code1 & 1u) != 0) {
			*h = height - *y;
			if (!(*h > 0)) return -1;
		}
		return 1;
	}
	// CNC_RESPELL_END B17

	//ENDP	Clip_Rect
}

/*
;***************************************************************************
;* Confine_Rect -- clip a given rectangle against a given window	   *
;*                                                                         *
;* INPUT:   &x,&y,w,h    -> Pointer to rectangle being clipped       *
;*          width,height     -> dimension of clipping window             *
;*                                                                         *
;* OUTPUT: a) Zero if the rectangle is totally contained by the 	   *
;*	      clipping window.						   *
;*	   c) A positive value if the rectangle	was shifted in position    *
;*	      to fix inside the clipping window, also the values pointed   *
;*	      by x, y, will adjusted to a new values	 		   *
;*									   *
;*  NOTE:  this function make not attempt to verify if the rectangle is	   *
;*	   bigger than the clipping window and at the same time wrap around*
;*	   it. If that is the case the result is meaningless		   *
;*=========================================================================*
; int Confine_Rect (int* x, int* y, int dw, int dh, int width, int height);          			   *
*/

extern "C" int __cdecl Confine_Rect ( int * x , int * y , int w , int h , int width , int height )
{
	
/*
	PROC	Confine_Rect C near
	uses	ebx, esi,edi
	arg	x:dword
	arg	y:dword
	arg	w:dword
	arg	h:dword
	arg	width :dword
	arg	height:dword
*/
	// CNC_RESPELL_BEGIN B18
	{
		int eax_ret = 0;
		{
			int32_t esi = -*x;
			int32_t edi = (int32_t)((uint32_t)w + (uint32_t)*x - (uint32_t)width - 1u);
			if ((esi & edi) >= 0) {
				eax_ret = 1;
				if (esi >= 0) {
					*x = 0;
				} else {
					edi += 1;
					*x = (int)(*x - edi);
				}
			}
		}
		{
			int32_t esi = -*y;
			int32_t edi = (int32_t)((uint32_t)h + (uint32_t)*y - (uint32_t)height - 1u);
			if ((esi & edi) >= 0) {
				eax_ret = 1;
				if (esi >= 0) {
					*y = 0;
				} else {
					edi += 1;
					*y = (int)(*y - edi);
				}
			}
		}
		return eax_ret;
	}
	// CNC_RESPELL_END B18
}









/*
; $Header: //depot/Projects/Mobius/QA/Project/Run/SOURCECODE/TIBERIANDAWN/WIN32LIB/DrawMisc.cpp#139 $
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Library routine                          *
;*                                                                         *
;*                    File Name : UNCOMP.ASM                               *
;*                                                                         *
;*                   Programmer : Christopher Yates                        *
;*                                                                         *
;*                  Last Update : 20 August, 1990   [CY]                   *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*                                                                         *
; ULONG LCW_Uncompress(BYTE *source, BYTE *dest, ULONG length);		   *
;*                                                                         *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

GLOBAL            C LCW_Uncompress          :NEAR

CODESEG

; ----------------------------------------------------------------
;
; Here are prototypes for the routines defined within this module:
;
; ULONG LCW_Uncompress(BYTE *source, BYTE *dest, ULONG length);
;
; ----------------------------------------------------------------
*/

extern "C" cnc_ulong __cdecl LCW_Uncompress(void *source, void *dest, cnc_ulong length_)
{
//PROC	LCW_Uncompress C near
//
//	USES ebx,ecx,edx,edi,esi
//
//	ARG	source:DWORD
//	ARG	dest:DWORD
//	ARG	length:DWORD
//;LOCALS
//	LOCAL a1stdest:DWORD
//	LOCAL maxlen:DWORD
//	LOCAL lastbyte:DWORD
//	LOCAL lastcom:DWORD
//	LOCAL lastcom1:DWORD
		
	unsigned long a1stdest;
	unsigned long  maxlen;
	unsigned long lastbyte;
	//unsigned long lastcom;
	//unsigned long lastcom1;

	// CNC_RESPELL_BEGIN B19
	{
		unsigned char *dst = (unsigned char *)dest;
		unsigned char *dst_start = dst;
		unsigned char const *srcp = (unsigned char const *)source;
		uint32_t length32 = (uint32_t)length_;
		for (;;) {
			uint32_t produced = (uint32_t)(dst - dst_start);
			uint32_t remaining = length32 - produced;
			if (remaining == 0) break;
			uint32_t maxlen = remaining;
			uint32_t op = *srcp++;
			if ((int8_t)op >= 0) {
				uint32_t count = (op / 16u) + 3u;
				if (count > maxlen) count = maxlen;
				uint32_t off = (op & 0xfu) * 256u + (uint32_t)*srcp++;
				unsigned char *copy_src = dst - off;
				for (uint32_t i = 0; i != count; i++) *dst++ = *copy_src++;
			} else if ((op & 0x40u) == 0) {
				if (op == 0x80u) break;
				uint32_t count = op & 0x3fu;
				if (count > maxlen) count = maxlen;
				for (uint32_t i = 0; i != count; i++) *dst++ = *srcp++;
			} else if (op == 0xfeu) {
				uint32_t count = (uint32_t)srcp[0] + (uint32_t)srcp[1] * 256u;
				unsigned char val = srcp[2];
				srcp += 3;
				if (count > maxlen) count = maxlen;
				memset(dst, val, count);
				dst += count;
			} else {
				uint32_t count;
				uint32_t off;
				if (op == 0xffu) {
					count = (uint32_t)srcp[0] + (uint32_t)srcp[1] * 256u;
					off = (uint32_t)srcp[2] + (uint32_t)srcp[3] * 256u;
					srcp += 4;
				} else {
					count = (op & 0x3fu) + 3u;
					off = (uint32_t)srcp[0] + (uint32_t)srcp[1] * 256u;
					srcp += 2;
				}
				if (count > maxlen) count = maxlen;
				unsigned char *copy_src = dst_start + off;
				for (uint32_t i = 0; i != count; i++) *dst++ = *copy_src++;
			}
		}
		return (cnc_ulong)(uint32_t)(dst - dst_start);
	}
	// CNC_RESPELL_END B19
}














/*
;***************************************************************************
;**   C O N F I D E N T I A L --- W E S T W O O D   A S S O C I A T E S   **
;***************************************************************************
;*                                                                         *
;*                 Project Name : Westwood 32 bit Library                  *
;*                                                                         *
;*                    File Name : TOPAGE.ASM                               *
;*                                                                         *
;*                   Programmer : Phil W. Gorrow                           *
;*                                                                         *
;*                   Start Date : June 8, 1994                             *
;*                                                                         *
;*                  Last Update : June 15, 1994   [PWG]                    *
;*                                                                         *
;*-------------------------------------------------------------------------*
;* Functions:                                                              *
;*   Buffer_To_Page -- Copies a linear buffer to a virtual viewport	   *
;* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - *

IDEAL
P386
MODEL USE32 FLAT

TRANSP	equ  0


INCLUDE ".\drawbuff.inc"
INCLUDE ".\gbuffer.inc"

CODESEG

;***************************************************************************
;* VVC::TOPAGE -- Copies a linear buffer to a virtual viewport		   *
;*                                                                         *
;* INPUT:	WORD	x_pixel		- x pixel on viewport to copy from *
;*		WORD	y_pixel 	- y pixel on viewport to copy from *
;*		WORD	pixel_width	- the width of copy region	   *
;*		WORD	pixel_height	- the height of copy region	   *
;*		BYTE *	src		- buffer to copy from		   *
;*		VVPC *  dest		- virtual viewport to copy to	   *
;*                                                                         *
;* OUTPUT:      none                                                       *
;*                                                                         *
;* WARNINGS:    Coordinates and dimensions will be adjusted if they exceed *
;*	        the boundaries.  In the event that no adjustment is 	   *
;*	        possible this routine will abort.  If the size of the 	   *
;*		region to copy exceeds the size passed in for the buffer   *
;*		the routine will automatically abort.			   *
;*									   *
;* HISTORY:                                                                *
;*   06/15/1994 PWG : Created.                                             *
;*=========================================================================*
 */ 

extern "C" cnc_long __cdecl Buffer_To_Page(int x_pixel, int y_pixel, int pixel_width, int pixel_height, void *src, void *dest)
{

/*
	PROC	Buffer_To_Page C near
	USES	eax,ebx,ecx,edx,esi,edi

	;*===================================================================
	;* define the arguements that our function takes.
	;*===================================================================
	ARG	x_pixel     :DWORD		; x pixel position in source
	ARG	y_pixel     :DWORD		; y pixel position in source
	ARG	pixel_width :DWORD		; width of rectangle to blit
	ARG	pixel_height:DWORD		; height of rectangle to blit
	ARG    	src         :DWORD		; this is a member function
	ARG	dest        :DWORD		; what are we blitting to

;	ARG	trans       :DWORD			; do we deal with transparents?

	;*===================================================================
	; Define some locals so that we can handle things quickly
	;*===================================================================
	LOCAL 	x1_pixel :dword
	LOCAL	y1_pixel :dword
	local	scr_x 	: dword
	local	scr_y 	: dword
	LOCAL	dest_ajust_width:DWORD
	LOCAL	scr_ajust_width:DWORD
	LOCAL	dest_area   :  dword
*/

	unsigned long x1_pixel;
	unsigned long y1_pixel;
	unsigned long scr_x;
	unsigned long scr_y;
	unsigned long dest_ajust_width;
	unsigned long scr_ajust_width;
	//unsigned long dest_area;

	// CNC_RESPELL_BEGIN B20
	{
		if (src == NULL) return 0;
		GraphicViewPortClass *dvp = (GraphicViewPortClass *)dest;
		unsigned char *dbase = (unsigned char *)(uintptr_t)(unsigned int)dvp->Offset;
		uint32_t scrx = 0;
		uint32_t scry = 0;
		uint32_t x1p = (uint32_t)x_pixel + (uint32_t)pixel_width;
		uint32_t y1p = (uint32_t)y_pixel + (uint32_t)pixel_height;
		uint32_t code0 = 0;
		uint32_t code1 = 0;
		code0 = (uint32_t)(((int32_t)x_pixel >> 31) & 1) * 8u;
		code0 |= (uint32_t)(((int32_t)((uint32_t)x_pixel - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4u;
		code0 |= (uint32_t)(((int32_t)y_pixel >> 31) & 1) * 2u;
		code0 |= (uint32_t)(((int32_t)((uint32_t)y_pixel - (uint32_t)(dvp->Height + 1)) >> 31) & 1);
		code0 ^= 5u;
		code1 = (uint32_t)(((int32_t)x1p >> 31) & 1) * 8u;
		code1 |= (uint32_t)(((int32_t)(x1p - (uint32_t)(dvp->Width + 1)) >> 31) & 1) * 4u;
		code1 |= (uint32_t)(((int32_t)y1p >> 31) & 1) * 2u;
		code1 |= (uint32_t)(((int32_t)(y1p - (uint32_t)(dvp->Height + 1)) >> 31) & 1);
		code1 ^= 5u;
		if ((code0 & code1) != 0) {
			return (cnc_long)(int32_t)(((y1p - (uint32_t)(dvp->Height + 1)) & ~0xffu) | (code0 & 0xffu));
		}
		if ((code0 | code1) != 0) {
			if ((code0 & 8u) != 0) {
				scrx = (uint32_t)(-(int32_t)x_pixel);
				x_pixel = 0;
			}
			if ((code0 & 2u) != 0) {
				scry = (uint32_t)(-(int32_t)y_pixel);
				y_pixel = 0;
			}
			if ((code1 & 4u) != 0) x1p = (uint32_t)dvp->Width;
			if ((code1 & 1u) != 0) y1p = (uint32_t)dvp->Height;
		}
		uint32_t dst_bpr = (uint32_t)(dvp->XAdd + dvp->Width + dvp->Pitch);
		unsigned char *dptr = dbase + (uint32_t)x_pixel + (uint32_t)y_pixel * dst_bpr;
		uint32_t dest_adj = dst_bpr + (uint32_t)x_pixel - x1p;
		unsigned char *sptr = (unsigned char *)src + scry * (uint32_t)pixel_width + scrx;
		uint32_t scr_adj = (uint32_t)pixel_width - x1p + (uint32_t)x_pixel;
		int32_t rows = (int32_t)(y1p - (uint32_t)y_pixel);
		if (!(rows > 0)) return (cnc_long)(int32_t)x1p;
		int32_t width = (int32_t)(x1p - (uint32_t)x_pixel);
		if (!(width > 0)) return (cnc_long)width;
		for (int32_t r = 0; r != rows; r++) {
			memcpy(dptr, sptr, (size_t)width);
			sptr += (uint32_t)width + scr_adj;
			dptr += (uint32_t)width + dest_adj;
		}
		return (cnc_long)width;
	}
	// CNC_RESPELL_END B20
}

			//ENDP	Buffer_To_Page
		//END









/*

;***************************************************************************
;* VVPC::GET_PIXEL -- Gets a pixel from the current view port		   *
;*                                                                         *
;* INPUT:	WORD the x pixel on the screen.				   *
;*		WORD the y pixel on the screen.				   *
;*                                                                         *
;* OUTPUT:      UBYTE the pixel at the specified location		   *
;*                                                                         *
;* WARNING:	If pixel is to be placed outside of the viewport then	   *
;*		this routine will abort.				   *
;*                                                                         *
;* HISTORY:                                                                *
;*   06/07/1994 PWG : Created.                                             *
;*=========================================================================*
	PROC	Buffer_Get_Pixel C near
	USES	ebx,ecx,edx,edi

	ARG    	this_object:DWORD				; this is a member function
	ARG	x_pixel:DWORD				; x position of pixel to set
	ARG	y_pixel:DWORD				; y position of pixel to set
*/

extern "C" int __cdecl Buffer_Get_Pixel(void * this_object, int x_pixel, int y_pixel)
{
	// CNC_RESPELL_BEGIN B21
	{
		GraphicViewPortClass *vp = (GraphicViewPortClass *)this_object;
		unsigned char *base = (unsigned char *)(uintptr_t)(unsigned int)vp->Offset;
		unsigned int eax = (unsigned int)x_pixel;
		if (eax >= (unsigned int)vp->Width) return (int)eax;
		eax = (unsigned int)y_pixel;
		if (eax >= (unsigned int)vp->Height) return (int)eax;
		unsigned int bpr = (unsigned int)(vp->Width + vp->XAdd + vp->Pitch);
		unsigned char *p = base + eax * bpr + (unsigned int)x_pixel;
		return (int)*p;
	}
	// CNC_RESPELL_END B21
}


