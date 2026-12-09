//
// Copyright 2020 Electronic Arts Inc.
//
// TiberianDawn.DLL and RedAlert.dll and corresponding source code is free
// software: you can redistribute it and/or modify it under the terms of
// the GNU General Public License as published by the Free Software Foundation,
// either version 3 of the License, or (at your option) any later version.
//
// TiberianDawn.DLL and RedAlert.dll and corresponding source code is distributed
// in the hope that it will be useful, but with permitted additional restrictions
// under Section 7 of the GPL. See the GNU General Public License in LICENSE.TXT
// distributed with this program. You should have received a copy of the
// GNU General Public License along with permitted additional restrictions
// with this program. If not, see https://github.com/electronicarts/CnC_Remastered_Collection

/* $Header: /CounterStrike/LZWOTRAW.CPP 1     3/03/97 10:25a Joe_bostic $ */
/***********************************************************************************************
 ***              C O N F I D E N T I A L  ---  W E S T W O O D  S T U D I O S               ***
 ***********************************************************************************************
 *                                                                                             *
 *                 Project Name : Command & Conquer                                            *
 *                                                                                             *
 *                    File Name : LZWOTRAW.CPP                                                 *
 *                                                                                             *
 *                   Programmer : Joe L. Bostic                                                *
 *                                                                                             *
 *                   Start Date : 07/02/96                                                     *
 *                                                                                             *
 *                  Last Update : July 2, 1996 [JLB]                                           *
 *                                                                                             *
 *---------------------------------------------------------------------------------------------*
 * Functions:                                                                                  *
 * - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#include "lzwotraw.h"
#include "straw.h"
#include <assert.h>
#include <string.h>

/***********************************************************************************************
 * LZWStraw::LZWStraw -- Constructor for LZW straw object.                                     *
 *=============================================================================================*/
LZWStraw::LZWStraw(CompControl control, int blocksize) :
        Control(control),
        Counter(0),
        Buffer(NULL),
        Buffer2(NULL),
        BlockSize(blocksize)
{
    Buffer = new char [blocksize];
    Buffer2 = new char [blocksize + sizeof(BlockHeader)];
}

/***********************************************************************************************
 * LZWStraw::~LZWStraw -- Destructor for the LZW straw.                                        *
 *=============================================================================================*/
LZWStraw::~LZWStraw(void)
{
    delete [] Buffer;
    delete [] Buffer2;
}


/***********************************************************************************************
 * LZWStraw::Get -- Fetch data through the LZW processor.                                      *
 *=============================================================================================*/
int LZWStraw::Get(void * destbuf, int slen)
{
    assert(Buffer != NULL);

    int total = 0;

    /*
    **	Verify parameters for legality.
    */
    if (destbuf == NULL || slen < 1) {
        return(0);
    }

    while (slen > 0) {

        /*
        **	Copy as much data is requested and available into the desired
        **	destination buffer.
        */
        if (Counter) {
            int len = (slen < Counter) ? slen : Counter;
            if (Control == DECOMPRESS) {
                memmove(destbuf, &Buffer[BlockHeader.UncompCount-Counter], len);
            } else {
                memmove(destbuf, &Buffer2[(BlockHeader.CompCount+sizeof(BlockHeader))-Counter], len);
            }
            destbuf = ((char *)destbuf) + len;
            slen -= len;
            Counter -= len;
            total += len;
        }
        if (slen == 0) break;

        if (Control == DECOMPRESS) {
            int incount = Straw::Get(&BlockHeader, sizeof(BlockHeader));
            if (incount != sizeof(BlockHeader)) break;

            char *staging_buffer = new char [BlockHeader.CompCount];
            incount = Straw::Get(staging_buffer, BlockHeader.CompCount);
            if (incount != BlockHeader.CompCount) break;

            unsigned int out_len = 0;
            lzo1x_decompress((const unsigned char*)staging_buffer, BlockHeader.CompCount, (unsigned char*)Buffer, &out_len, NULL);
            BlockHeader.UncompCount = (unsigned short)out_len;
            delete [] staging_buffer;
            Counter = BlockHeader.UncompCount;
        } else {
            BlockHeader.UncompCount = (unsigned short)Straw::Get(Buffer, BlockSize);
            if (BlockHeader.UncompCount == 0) break;
            int len = sizeof (Buffer2) - sizeof (BlockHeader);
            char *dictionary = new char [LZO1X_MEM_COMPRESS];
            unsigned int comp_len = 0;
            lzo1x_1_compress((const unsigned char*)Buffer, BlockHeader.UncompCount, (unsigned char*)&Buffer2[sizeof(BlockHeader)], &comp_len, dictionary);
            BlockHeader.CompCount = (unsigned short)comp_len;
            delete [] dictionary;
            memmove(Buffer2, &BlockHeader, sizeof(BlockHeader));
            Counter = BlockHeader.CompCount+sizeof(BlockHeader);
        }
    }

    return(total);
}