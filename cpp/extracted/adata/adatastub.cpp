// The behavioural half of the `adata` closure.
//
//   * `AnimTypes` -- the fixed heap `INIT.CPP` sizes with `Set_Heap(ANIM_COUNT)`;
//     the bounded storage is in `adatastub.h`.
//   * `Theaters` / `LastTheater` -- the shipped `CONST.CPP:649-653` suffixes
//     and the shared theatre latch `AnimTypeClass::Init` compares against.
#include "adata.h"

TFixedIHeapClass AnimTypes;

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE","TEMPERAT","TEM"},
	{"SNOW","SNOW","SNO"},
	{"INTERIOR","INTERIOR","INT"},
};

TheaterType LastTheater = THEATER_NONE;
