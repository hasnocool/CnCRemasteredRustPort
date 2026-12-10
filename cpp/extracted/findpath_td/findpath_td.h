// `TIBERIANDAWN/FOOT.H`'s FootClass surface the findpath unit defines, plus the
// unit's one free function. The shipped class is de-virtualised: the members
// and methods below are exactly the ones the live bodies reach (Coord and
// Team fields; Risk/Owner/Can_Enter_Cell answered by the stub recorders;
// Distance the AbstractClass member spelling over Coord), at shipped widths.
#ifndef FINDPATH_TD_H
#define FINDPATH_TD_H

#include "findpathstub.h"

class FootClass
{
	public:
		COORDINATE Coord;
		TeamClass *Team;
		SpecialClass Special;

		FootClass(void) : Coord(0), Team(0) {}

		int Distance(COORDINATE coord) const
		{
			return (::Distance(Coord, coord));
		}
		bool Is_Selected_By_Player(void) const
		{
			return (CNC_Findpath_SelectedValue != 0);
		}
		int Risk(void) const
		{
			return (CNC_Findpath_RiskValue);
		}
		HousesType Owner(void) const
		{
			return (CNC_Findpath_OwnerValue);
		}
		MoveType Can_Enter_Cell(CELL cell, FacingType from = FACING_NONE) const
		{
			(void)from;
			if (CNC_Findpath_UseCanEnterTable) {
				unsigned int idx = (unsigned short)cell;
				if (idx < (unsigned int)MAP_CELL_TOTAL) {
					return (CNC_Findpath_CanEnterTable[idx]);
				}
			}
			return (CNC_Findpath_DefaultMove);
		}

		bool Unravel_Loop(PathType *path, CELL &cell, FacingType &dir, int sx, int sy, int dx, int dy, MoveType threshhold);
		bool Register_Cell(PathType *path, CELL cell, FacingType dir, int cost, MoveType threshhold);
		PathType * Find_Path(CELL dest, FacingType *final_moves, int maxlen, MoveType threshhold);
		bool Follow_Edge(CELL start, CELL target, PathType *path, FacingType search, FacingType olddir, int threat, int threat_stage, int max_cells, MoveType threshhold);
		int Optimize_Moves(PathType *path, MoveType threshhold);
		CELL Safety_Point(CELL src, CELL dst, int start, int max);
		int Passable_Cell(CELL cell, FacingType face, int threat, MoveType threshhold);
		void Debug_Draw_Map(char *txt, CELL start, CELL dest, bool pause);
		void Debug_Draw_Path(PathType *path);
};

int Point_Relative_To_Line(int x, int z, int x1, int z1, int x2, int z2);

#endif
