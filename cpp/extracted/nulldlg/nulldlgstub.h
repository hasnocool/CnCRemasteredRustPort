// The closure `nulldlg.cpp` needs from the object model.
//
// `REDALERT/NULLDLG.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped`
// (and with the protocol defines): the unit is 1 own live line --
//
//     GameType Select_Serial_Dialog(void) { return GAME_NORMAL; }
//
// Everything else in the shipped file sits inside `#if (0)//PG` (line 58 to
// the closing `#endif` at end of file) and is compiled out of every build;
// it is kept verbatim in the extraction and never translated. So the closure
// is one type and one enumerator, both from `SESSION.H`.
//
// `GameType` is `SESSION.H`'s `GameEnum`, verbatim: `GAME_NORMAL` is the
// first enumerator, hence 0, and the whole module is that one return.
#ifndef NULLDLGSTUB_H
#define NULLDLGSTUB_H

/* `SESSION.H:117-127`, verbatim. */
typedef enum GameEnum {
	GAME_NORMAL,									// not multiplayer
	GAME_MODEM,										// modem game
	GAME_NULL_MODEM,								// NULL-modem
	GAME_IPX,										// IPX Network game
	GAME_INTERNET,									// Internet H2H
	GAME_SKIRMISH,									// 1 plr vs. AI's
	GAME_TEN,										// TEN Network game
	GAME_MPATH,										// MPath Network game
	GAME_GLYPHX_MULTIPLAYER						// Multiplayer game controlled by the GLYPHX engine. ST - 5/14/2019 11:41AM
} GameType;

/* `FUNCTION.H:809`. */
GameType Select_Serial_Dialog( void );

#endif
