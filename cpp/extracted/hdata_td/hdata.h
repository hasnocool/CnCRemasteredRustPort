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

/* $Header:   F:\projects\c&c\vcs\code\house.h_v   2.21   16 Oct 1995 16:46:14   JOE_BOSTIC  $ */
/***********************************************************************************************
 ***              C O N F I D E N T I A L  ---  W E S T W O O D  S T U D I O S               ***
 ***********************************************************************************************
 *                                                                                             *
 *                 Project Name : Command & Conquer                                            *
 *                                                                                             *
 *                    File Name : HOUSE.H                                                      *
 *                                                                                             *
 *                   Programmer : Joe L. Bostic                                                *
 *                                                                                             *
 *                   Start Date : May 21, 1994                                                 *
 *                                                                                             *
 *                  Last Update : May 21, 1994   [JLB]                                         *
 *                                                                                             *
 *---------------------------------------------------------------------------------------------*
 * Functions:                                                                                  *
 * - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#ifndef HOUSE_H
#define HOUSE_H

#include "hdatastub.h"

/**********************************************************************
**	Each house has certain unalienable characteristics. This structure
**	elaborates these.
*/
class HouseTypeClass {
	public:

		/*
		**	This is the house number (enum). This is a unique identification
		**	number for the house.
		*/
		HousesType House;

		/*
		**	The INI name of the house is pointed to by this element. This is the
		**	identification name used in the scenario INI file.
		*/
		char const *IniName;

		/*
		**	The full name (translated) of the house is identified by this number.
		**	The actual text of the name is located in a text file loaded at run
		**	time.
		*/
		int FullName;

		/*
		**	This is the filename suffix to use when creating a house specific
		**	file name. It is three characters long.
		*/
		char Suffix[4];

		/*
		**	This is the "lemon percentage" to use when determining if a particular
		**	object owned by this house is to be flagged as a "lemon". Objects so
		**	flagged have a greater break-down chance. The percentage is expressed
		**	as a fixed point number with 0x000 meaning 0% and 0x100 meaning 100%.
		*/
		unsigned Lemon;

		/*
		**	Each house is assigned a unique identification color to be used on the
		**	radar map and other color significant areas.
		*/
		unsigned char Color;

		unsigned char BrightColor;

		/*
		**	This points to the default remap table for this house.
		*/
		unsigned char const * RemapTable;
		PlayerColorType RemapColor;

		/*
		**	This is a unique ASCII character used when constructing filenames. It
		**	serves a similar purpose as the "Suffix" element, but is only one
		**	character long.
		*/
		char Prefix;

		/*
		**	This controls the various general adjustments to the house owned
		**	unit and building ratings. The default value for these ratings is 1.0.
		*/
		float FirepowerBias;
		float GroundspeedBias;
		float AirspeedBias;
		float ArmorBias;
		float ROFBias;
		float CostBias;
		float BuildSpeedBias;

		//------------------------------------------------------------------------
		HouseTypeClass(HousesType house,
							char const *ini,
							int fullname,
							char const *ext,
							int lemon,
							int color,
							int bright_color,
							PlayerColorType remapcolor,
							unsigned char const * remap,
							char prefix);

		static HousesType  From_Name(char const *name);
		static HouseTypeClass const &  As_Reference(HousesType house);
		static void One_Time(void);

	private:
		static HouseTypeClass const * const Pointers[HOUSE_COUNT];
};

#endif
