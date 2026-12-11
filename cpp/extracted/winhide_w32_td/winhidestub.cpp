#include "winhide_w32_td.h"

int WindowList[16][9];

void CNC_WINHIDE_W32_TD_Reset(void)
{
	int i, j;
	for (i = 0; i < 16; i++) {
		for (j = 0; j < 9; j++) WindowList[i][j] = 0;
	}
}

void CNC_WINHIDE_W32_TD_SetCell(int window, int index, int value)
{
	if (window >= 0 && window < 16 && index >= 0 && index < 9) WindowList[window][index] = value;
}

int CNC_WINHIDE_W32_TD_GetCell(int window, int index)
{
	if (window >= 0 && window < 16 && index >= 0 && index < 9) return(WindowList[window][index]);
	return(0);
}
