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

/* lzo1x_c.c -- standalone LZO1X-1 compressor

   This file is part of the LZO real-time data compression library.

   Copyright (C) 1996 Markus Franz Xaver Johannes Oberhumer

   The LZO library is free software; you can redistribute it and/or
   modify it under the terms of the GNU Library General Public
   License as published by the Free Software Foundation; either
   version 2 of the License, or (at your option) any later version.

   The LZO library is distributed in the hope that it will be useful,
   but WITHOUT ANY WARRANTY; without even the implied warranty of
   MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
   Library General Public License for more details.

   You should have received a copy of the GNU Library General Public
   License along with the LZO library; see the file COPYING.LIB.
   If not, write to the Free Software Foundation, Inc.,
   675 Mass Ave, Cambridge, MA 02139, USA.

   Markus F.X.J. Oberhumer
   markus.oberhumer@jk.uni-linz.ac.at
 */


#include <limits.h>
#include "lzo1x.h"

#if !defined(LZO1X) && !defined(LZO1Y)
#  define LZO1X
#endif

#define NDEBUG
#include <assert.h>
#include "lzo_conf.h"

/***********************************************************************
// Translation pre-pass (see docs/hybrid-migration.md, "the lzo family").
//
// The original `do_compress` jumps forward across branches:
//
//     goto match;         -- twice, from the dict-hit test to `match:`
//     goto code_match;    -- from `match:` to `code_match:`
//     goto m3_m4_len;     -- from the M3 encoding into the M4 branch
//     goto m3_m4_offset;  -- twice, from the M3/M4 encodings to the
//                            offset bytes at the tail of the other branch
//
// Rust has no forward goto, so the loop body is restructured as an explicit
// state machine. The state names are the original labels; the statements in
// each state are the original's, so the differential harness (whose
// reference is the original goto-based source) checks the rewrite byte for
// byte.
//
// State map:
//   S_HEAD          top of `while (1)`: dict lookup and hit test
//   S_MATCH         match: (store the pending literal run)
//   S_CODE_MATCH    code_match: (emit the match header)
//   S_M3_M4_LEN     m3_m4_len: (emit the extended M3/M4 length bytes)
//   S_M3_M4_OFFSET  m3_m4_offset: (emit the two offset bytes)
//   S_TAIL          `ii = ip; if (ip >= ip_end) break; DVAL_FIRST(...)`
//   S_DONE          after the `while (1)` loop
//
// Edge notes, checked against the original:
//   * the mismatch path with m_off <= M2_MAX_OFFSET writes its two header
//     bytes and falls straight to S_TAIL (past the extended-match branch);
//   * m3_m4_offset: is the TAIL of the extended-match branch, so the
//     extended paths with short lengths fall into it, exactly as the
//     original's fall-through does;
//   * the M3/M4 mismatch paths and the extended paths with long matches
//     reach S_M3_M4_OFFSET (the latter via S_M3_M4_LEN), which returns to
//     S_TAIL;
//   * falling out of the `while (1)` (the `break` in S_HEAD and S_TAIL)
//     reaches S_DONE, the final literal run.
************************************************************************/

#define M1_MAX_OFFSET	0x0400
#if defined(LZO1X)
#define M2_MAX_OFFSET	0x0800
#elif defined(LZO1Y)
#define M2_MAX_OFFSET	0x0400
#endif
#define M3_MAX_OFFSET	0x4000
#define M4_MAX_OFFSET	0xbfff

#define MX_MAX_OFFSET	(M1_MAX_OFFSET + M2_MAX_OFFSET)

#define M1_MARKER		0
#define M2_MARKER		64
#define M3_MARKER		32
#define M4_MARKER		16


#define _DV2(p,shift1,shift2) \
		(((( (lzo_uint)(p[2]) << shift1) ^ p[1]) << shift2) ^ p[0])
#define _DV(p,shift) 		_DV2(p,shift,shift)
#define DVAL_NEXT(dv,p) \
		dv ^= p[-1]; dv = (((dv) >> 5) ^ ((lzo_uint)(p[2]) << (2*5)))
#define DVAL_FIRST(dv,p)	dv = _DV((p),5)
#define DVAL_LOOKAHEAD		(12)
#define MIN_LOOKAHEAD		(DVAL_LOOKAHEAD)

#if defined(LZO1X)
#define _DINDEX(dv,p)		((40799u * (dv)) >> 5)
#define DINDEX(dv,p)		(((_DINDEX(dv,p)) & 0x3fff) << 0)
#elif defined(LZO1Y)
#define _DINDEX(dv,p)		((40799u * (dv)) >> 5)
#define DINDEX(dv,p)		(((_DINDEX(dv,p)) & 0x3fff) << 0)
#endif
#define UPDATE_D(dict,cycle,dv,p)		dict[ DINDEX(dv,p) ] = (p)
#define UPDATE_I(dict,cycle,index,p)	dict[index] = (p)

#define LZO_CHECK_MPOS_NON_DET(m_pos,m_off,in,ip,max_offset) \
	( \
		(m_pos < in || (m_off = ip - m_pos) <= 0 || m_off > max_offset) )


static int do_compress     ( const lzo_byte *in , lzo_uint  in_len,
                                   lzo_byte *out, lzo_uint *out_len,
                                   lzo_voidp wrkmem )
{
	register const lzo_byte *ip;
	lzo_uint dv;
	lzo_byte *op;
	const lzo_byte * const in_end = in + in_len;
	const lzo_byte * const ip_end = in + in_len - 9 - 4;
	const lzo_byte *ii;
	const lzo_bytepp const dict = (const lzo_bytepp) wrkmem;

	/* State-machine locals, hoisted from the original loop body. */
	register const lzo_byte *m_pos;
	lzo_uint m_len;
	lzo_ptrdiff_t m_off;
	lzo_uint lit;

	enum {
		S_HEAD,
		S_MATCH,
		S_CODE_MATCH,
		S_M3_M4_LEN,
		S_M3_M4_OFFSET,
		S_TAIL,
		S_DONE
	};
	int state = S_HEAD;

	op = out;
	ip = in;
	ii = ip;

	DVAL_FIRST(dv,ip); UPDATE_D(dict,cycle,dv,ip); ip++;
	DVAL_NEXT(dv,ip);  UPDATE_D(dict,cycle,dv,ip); ip++;
	DVAL_NEXT(dv,ip);  UPDATE_D(dict,cycle,dv,ip); ip++;
	DVAL_NEXT(dv,ip);  UPDATE_D(dict,cycle,dv,ip); ip++;

	while (state != S_DONE) {
		switch (state) {
		case S_HEAD: {
			lzo_uint dindex = DINDEX(dv,ip);
			m_pos = dict[dindex];
			UPDATE_I(dict,cycle,dindex,ip);

			if (LZO_CHECK_MPOS_NON_DET(m_pos,m_off,in,ip,M4_MAX_OFFSET)) {
			}
#if defined(LZO_UNALIGNED_OK_2)
			else
				if (* (unsigned short *) m_pos != * (unsigned short *) ip)
#else
			else
				if (m_pos[0] != ip[0] || m_pos[1] != ip[1])
#endif
			{
			} else {
				if (m_pos[2] == ip[2]) {
					lit = ip - ii;
					m_pos += 3;
					if (m_off <= M2_MAX_OFFSET)
						{ state = S_MATCH; break; }			/* goto match */

					/* better compression, but slower */
					if (lit == 3) {
						assert(op - 2 > out); op[-2] |= LZO_BYTE(3);
						*op++ = *ii++; *op++ = *ii++; *op++ = *ii++;
						state = S_CODE_MATCH; break;		/* goto code_match */
					}

					if (*m_pos == ip[3]) {
						state = S_MATCH; break;				/* goto match */
					}
				} else {
					/* still need a better way for finding M1 matches */
				}
			}

			/* a literal */
			++ip;
			if (ip >= ip_end) {
				state = S_DONE;
				break;
			}
			DVAL_NEXT(dv,ip);
			/* continue: back to the top of the while (1) */
			break;
		}

		case S_MATCH: {
			/* match: */

			/* store current literal run */
			if (lit > 0) {
				register lzo_uint t = lit;

				if (t <= 3) {
					assert(op - 2 > out);
					op[-2] |= LZO_BYTE(t);
				} else {
					if (t <= 18) {
						*op++ = LZO_BYTE(t - 3);
					} else {
						register lzo_uint tt = t - 18;

						*op++ = 0;
						while (tt > 255) {
							tt -= 255;
							*op++ = 0;
						}
						assert(tt > 0);
						*op++ = LZO_BYTE(tt);
					}
				}

				do {
					*op++ = *ii++;
				} while (--t > 0);
			}

			state = S_CODE_MATCH;			/* falls into code_match: */
			break;
		}

		case S_CODE_MATCH: {
			/* code_match: */
			assert(ii == ip);
			ip += 3;
			if (*m_pos++ != *ip++ || *m_pos++ != *ip++ || *m_pos++ != *ip++ ||
			    *m_pos++ != *ip++ || *m_pos++ != *ip++ || *m_pos++ != *ip++)
			{
				--ip;
				m_len = ip - ii;
				assert(m_len >= 3); assert(m_len <= 8);

				if (m_off <= M2_MAX_OFFSET) {
					m_off -= 1;
					*op++ = LZO_BYTE(((m_len - 1) << 5) | ((m_off & 7) << 2));
					*op++ = LZO_BYTE(m_off >> 3);
					state = S_TAIL;
				} else {
					if (m_off <= M3_MAX_OFFSET) {
						m_off -= 1;
						*op++ = LZO_BYTE(M3_MARKER | (m_len - 2));
						state = S_M3_M4_OFFSET;			/* goto m3_m4_offset */
					} else {
						m_off -= 0x4000;
						assert(m_off > 0); assert(m_off <= 0x7fff);
						*op++ = LZO_BYTE(M4_MARKER |
						                 ((m_off & 0x4000) >> 11) | (m_len - 2));
						state = S_M3_M4_OFFSET;			/* goto m3_m4_offset */
					}
				}
			} else {
				const lzo_byte *end;
				end = in_end;
				while (ip < end && *m_pos == *ip) {
					m_pos++;
					ip++;
				}
				m_len = (ip - ii);
				assert(m_len >= 3);

				/* Both short-length paths fall through to m3_m4_offset:
				 * the label is the tail of this (extended-match) branch. */
				if (m_off <= M3_MAX_OFFSET) {
					m_off -= 1;
					if (m_len <= 33) {
						*op++ = LZO_BYTE(M3_MARKER | (m_len - 2));
						state = S_M3_M4_OFFSET;
					} else {
						m_len -= 33;
						*op++ = M3_MARKER | 0;
						state = S_M3_M4_LEN;			/* goto m3_m4_len */
					}
				} else {
					m_off -= 0x4000;
					assert(m_off > 0); assert(m_off <= 0x7fff);
					if (m_len <= 9) {
						*op++ = LZO_BYTE(M4_MARKER |
						                 ((m_off & 0x4000) >> 11) | (m_len - 2));
						state = S_M3_M4_OFFSET;
					} else {
						m_len -= 9;
						*op++ = LZO_BYTE(M4_MARKER | ((m_off & 0x4000) >> 11));
						state = S_M3_M4_LEN;			/* m3_m4_len: */
					}
				}
			}
			break;
		}

		case S_M3_M4_LEN: {
			/* m3_m4_len: */
			while (m_len > 255) {
				m_len -= 255;
				*op++ = 0;
			}
			assert(m_len > 0);
			*op++ = LZO_BYTE(m_len);
			state = S_M3_M4_OFFSET;		/* falls through to m3_m4_offset: */
			break;
		}

		case S_M3_M4_OFFSET: {
			/* m3_m4_offset: */
			*op++ = LZO_BYTE((m_off & 63) << 2);
			*op++ = LZO_BYTE(m_off >> 6);
			state = S_TAIL;
			break;
		}

		case S_TAIL: {
			ii = ip;
			if (ip >= ip_end) {
				state = S_DONE;
				break;
			}
			DVAL_FIRST(dv,ip);
			state = S_HEAD;
			break;
		}

		case S_DONE:
		default:
			break;
		}
	}

	/* store final literal run */
	if (in_end - ii > 0) {
		register lzo_uint t = in_end - ii;

		if (op == out && t <= 238) {
			*op++ = LZO_BYTE(17 + t);
		} else {
			if (t <= 3) {
				op[-2] |= LZO_BYTE(t);
			} else {
				if (t <= 18) {
					*op++ = LZO_BYTE(t - 3);
				} else {
					register lzo_uint tt = t - 18;

					*op++ = 0;
					while (tt > 255) {
						tt -= 255;
						*op++ = 0;
					}
					assert(tt > 0);
					*op++ = LZO_BYTE(tt);
				}
			}
		}
		do {
			*op++ = *ii++;
		} while (--t > 0);
	}

	*out_len = op - out;
	return LZO_E_OK;
}


/***********************************************************************
// public entry point
************************************************************************/

int lzo1x_1_compress     ( const lzo_byte *in , lzo_uint  in_len,
                                 lzo_byte *out, lzo_uint *out_len,
                                 lzo_voidp wrkmem )
{
	lzo_byte *op = out;
	int r = LZO_E_OK;

	if (in_len <= 0)
		*out_len = 0;
	else if (in_len <= 9 + 4)
	{
		*op++ = LZO_BYTE(17 + in_len);
		do *op++ = *in++; while (--in_len > 0);
		*out_len = op - out;
	}
	else
		r = do_compress(in,in_len,out,out_len,wrkmem);

	if (r == LZO_E_OK)
	{
		op = out + *out_len;
		*op++ = M4_MARKER | 1;
		*op++ = 0;
		*op++ = 0;
		*out_len += 3;
	}

	return r;
}


/*
vi:ts=4
*/
