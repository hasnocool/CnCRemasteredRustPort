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

/* lzo1x_d.c -- standalone LZO1X decompressor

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


#include "lzo1x.h"
#ifndef NDEBUG
#define NDEBUG
#endif
#include <assert.h>

#if !defined(LZO1X) && !defined(LZO1Y)
#  define LZO1X
#endif

#if 1
#  define TEST_IP				1
#else
#  define TEST_IP				(ip < ip_end)
#endif

/***********************************************************************
// Translation pre-pass (see docs/hybrid-migration.md, "the lzo family").
//
// The original jumps FORWARD into the middle of two nested loops:
//
//     goto first_literal_run;   -- from the entry, into the outer loop body
//     goto match;               -- twice, into the inner loop's else branch
//     goto match_done;
//     goto eof_found;
//
// Rust has no forward goto and cpp2rust's block-label lowering cannot
// express a jump to a sibling block, so the function is restructured as an
// explicit state machine. Every state is named for the original label it
// replaces, and every statement is the original's, so the differential
// harness (which runs the original goto-based source as its reference)
// can check the rewrite byte for byte.
//
// State map:
//   S_START             the original function prologue + `if (*ip > 17)`
//   S_OUTER_HEAD        the outer `while (TEST_IP)` test and body head
//   S_FIRST_LITERAL_RUN first_literal_run:
//   S_INNER_TEST        the inner `while (TEST_IP)` test at its back edge
//   S_INNER_BODY        the inner loop body head (`if (t < 16) M1 else match:`)
//   S_MATCH             match: (the M2/M3/M4 decode and copy)
//   S_MATCH_DONE        match_done:
//   S_EOF_FOUND         eof_found:
//
// Edge notes, checked against the original:
//   * entering via `goto first_literal_run` skips the outer TEST_IP test;
//   * entering via `goto match` skips BOTH loop tests and the `t < 16`
//     check, landing directly on the M2/M3/M4 decode;
//   * match_done's `break` leaves the inner loop to the outer loop's
//     back-edge test (S_OUTER_HEAD), and its continue path runs the inner
//     loop's back-edge test (S_INNER_TEST) before the next body;
//   * falling out of either loop test lands on eof_found, because
//     eof_found: follows the outer loop directly.
************************************************************************/

int lzo1x_decompress     ( const lzo_byte *in , lzo_uint  in_len,
                                 lzo_byte *out, lzo_uint *out_len,
                                 lzo_voidp )
{
	register lzo_byte *op;
	register const lzo_byte *ip;
	register lzo_uint t;
	register const lzo_byte *m_pos;
	const lzo_byte * const ip_end = in + in_len;

	enum {
		S_START,
		S_OUTER_HEAD,
		S_FIRST_LITERAL_RUN,
		S_INNER_TEST,
		S_INNER_BODY,
		S_MATCH,
		S_MATCH_DONE,
		S_EOF_FOUND
	};
	int state = S_START;

	*out_len = 0;

	op = out;
	ip = in;

	while (state != S_EOF_FOUND)
	{
		switch (state)
		{
		case S_START:
			if (*ip > 17)
			{
				t = *ip++ - 17;
				state = S_FIRST_LITERAL_RUN;	/* goto first_literal_run */
			}
			else
			{
				state = S_OUTER_HEAD;
			}
			break;

		case S_OUTER_HEAD:
			if (TEST_IP)
			{
				t = *ip++;
				if (t >= 16)
				{
					state = S_MATCH;			/* goto match */
					break;
				}
				/* a literal run */
				if (t == 0)
				{
					t = 15;
					while (*ip == 0)
						t += 255, ip++;
					t += *ip++;
				}
				/* copy literals */
				*op++ = *ip++; *op++ = *ip++; *op++ = *ip++;
				state = S_FIRST_LITERAL_RUN;
			}
			else
			{
				/* falls out of the outer loop, onto eof_found */
				state = S_EOF_FOUND;
			}
			break;

		case S_FIRST_LITERAL_RUN:
			/* first_literal_run: */
			do *op++ = *ip++; while (--t > 0);

			t = *ip++;

			if (t >= 16)
			{
				state = S_MATCH;				/* goto match */
				break;
			}
#if defined(LZO1X)
			m_pos = op - 1 - 0x800;
#elif defined(LZO1Y)
			m_pos = op - 1 - 0x400;
#endif
			m_pos -= t >> 2;
			m_pos -= *ip++ << 2;
			*op++ = *m_pos++; *op++ = *m_pos++; *op++ = *m_pos++;
			state = S_MATCH_DONE;				/* goto match_done */
			break;

		case S_INNER_TEST:
			/* the inner `while (TEST_IP)` back-edge test */
			if (TEST_IP)
			{
				state = S_INNER_BODY;
			}
			else
			{
				state = S_EOF_FOUND;
			}
			break;

		case S_INNER_BODY:
			if (t < 16)							/* a M1 match */
			{
				m_pos = op - 1;
				m_pos -= t >> 2;
				m_pos -= *ip++ << 2;
				*op++ = *m_pos++; *op++ = *m_pos++;
				state = S_MATCH_DONE;
			}
			else
			{
				state = S_MATCH;				/* match: */
			}
			break;

		case S_MATCH:
			/* match: */
			if (t >= 64)						/* a M2 match */
			{
				m_pos = op - 1;
#if defined(LZO1X)
				m_pos -= (t >> 2) & 7;
				m_pos -= *ip++ << 3;
				t = (t >> 5) - 1;
#elif defined(LZO1Y)
				m_pos -= (t >> 2) & 3;
				m_pos -= *ip++ << 2;
				t = (t >> 4) - 3;
#endif
			}
			else if (t >= 32)					/* a M3 match */
			{
				t &= 31;
				if (t == 0)
				{
					t = 31;
					while (*ip == 0)
						t += 255, ip++;
					t += *ip++;
				}
				m_pos = op - 1;
				m_pos -= *ip++ >> 2;
				m_pos -= *ip++ << 6;
			}
			else								/* a M4 match */
			{
				m_pos = op;
				m_pos -= (t & 8) << 11;
				t &= 7;
				if (t == 0)
				{
					t = 7;
					while (*ip == 0)
						t += 255, ip++;
					t += *ip++;
				}
				m_pos -= *ip++ >> 2;
				m_pos -= *ip++ << 6;
				if (m_pos == op)
				{
					state = S_EOF_FOUND;		/* goto eof_found */
					break;
				}
				m_pos -= 0x4000;
			}
			*op++ = *m_pos++; *op++ = *m_pos++;
			do *op++ = *m_pos++; while (--t > 0);
			state = S_MATCH_DONE;
			break;

		case S_MATCH_DONE:
			/* match_done: */
			t = ip[-2] & 3;
			if (t == 0)
			{
				/* break: out of the inner loop, onto the outer back-edge */
				state = S_OUTER_HEAD;
				break;
			}
			/* copy literals */
			do *op++ = *ip++; while (--t > 0);
			t = *ip++;
			state = S_INNER_TEST;
			break;

		case S_EOF_FOUND:
		default:
			break;
		}
	}

	/* eof_found: */
	assert(t == 1);
	*out_len = op - out;
	return (ip == ip_end ? LZO_E_OK : LZO_E_ERROR);
}


/*
vi:ts=4
*/
