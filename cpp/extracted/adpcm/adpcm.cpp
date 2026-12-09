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

#include "adpcm.h"

extern "C" {
#include "adpcmstub.h"
#include "itable.cpp"
#include "dtable.cpp"


void sosCODECInitStream(_SOS_COMPRESS_INFO* info)
{
	info->dwSampleIndex = 0;
	info->dwPredicted = 0;
}


cnc_ulong sosCODECDecompressData(_SOS_COMPRESS_INFO* info, cnc_ulong numbytes)
{
	cnc_ulong token;
	cnc_long sample;
	unsigned int fastindex;
	unsigned char *inbuff;
	unsigned short *outbuff;

	inbuff = (unsigned char *)info->lpSource;
	outbuff = (unsigned short *)info->lpDest;

	// Preload variables before the big loop
	fastindex = (unsigned int)info->dwSampleIndex;
	sample = info->dwPredicted;

	// The shipped spelling uses `goto SkipLoop` around the same loop. The
	// guarded `if` is the identical control flow, and cpp2rust lowers it
	// without a label.
	if (numbytes) {
		do {
			// First nibble
			token = *inbuff++;
			fastindex += token & 0x0f;
			sample += DiffTable[fastindex];
			fastindex = IndexTable[fastindex];
			if (sample > 32767L)
				sample = 32767L;
			if (sample < -32768L)
				sample = -32768L;
			*outbuff++ = (unsigned short)sample;

			// Second nibble
			fastindex += token >> 4;
			sample += DiffTable[fastindex];
			fastindex = IndexTable[fastindex];
			if (sample > 32767L)
				sample = 32767L;
			if (sample < -32768L)
				sample = -32768L;
			*outbuff++ = (unsigned short)sample;
		} while(--numbytes);
	}

	// Put local vars back
	info->dwSampleIndex = (cnc_ulong)fastindex;
	info->dwPredicted = sample;
	return(numbytes << 2);
}

}