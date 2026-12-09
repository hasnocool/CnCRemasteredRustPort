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

#ifndef ADPCMSTUB_H
#define ADPCMSTUB_H

#include <stdint.h>

// The closure: SOS compression state, index table, difference table.
// All transcribed from the shipped REDALERT/WIN32LIB/SOSCOMP.H,
// ITABLE.CPP, and DTABLE.CPP, with the Win32 widths pinned: the shipped
// MSVC build's `long` / `unsigned long` are 32 bits, not the host's 64.

#ifdef __cplusplus
extern "C" {
#endif

typedef int32_t  cnc_long;
typedef uint32_t cnc_ulong;

// SOS compression info structure - exactly as shipped, with the widths pinned.
typedef struct _SOS_COMPRESS_INFO {
    char       *lpSource;
    char       *lpDest;
    cnc_ulong dwCompSize;
    cnc_ulong dwUnCompSize;
    cnc_ulong dwSampleIndex;
    cnc_long  dwPredicted;
    cnc_long  dwDifference;
    short      wCodeBuf;
    short      wCode;
    short      wStep;
    short      wIndex;

    cnc_ulong dwSampleIndex2;
    cnc_long  dwPredicted2;
    cnc_long  dwDifference2;
    short      wCodeBuf2;
    short      wCode2;
    short      wStep2;
    short      wIndex2;
    short      wBitSize;
    short      wChannels;
} _SOS_COMPRESS_INFO;

// ADPCM constants from shipped headers
#define ADPCM_MAX_INDEX 88
#define ADPCM_SAMPLE_RATE 22050

// The index table - 89 indices x 16 tokens = 1424 entries
extern uint16_t IndexTable[1424];

// The difference table - 89 indices x 16 tokens = 1424 entries
extern cnc_long DiffTable[1424];

// Function declarations
void sosCODECInitStream(_SOS_COMPRESS_INFO* info);
cnc_ulong sosCODECDecompressData(_SOS_COMPRESS_INFO* info, cnc_ulong numbytes);

#ifdef __cplusplus
}
#endif

#endif // ADPCMSTUB_H