// TIBERIANDAWN/JSHELL.CPP's declarations, as `FUNCTION.H` carries them.
//
// The Tiberian Dawn tree's `JSHELL.H` is the `Keyboard` interface class, not
// these functions; `FUNCTION.H:515-523` declares the four file/table helpers
// and the two translucent-table builders, and the unit defines the rest itself.
// This header carries those declarations and includes `jshellstub.h` on the
// way, so `JSHELL.CPP`'s one include reaches the whole closure.
#ifndef JSHELL_TD_H
#define JSHELL_TD_H

#include "jshellstub.h"

/* `FUNCTION.H:515-523`. */
int32_t Load_Uncompress(FileClass &file, BuffType &uncomp_buff, BuffType &dest_buff, void *reserved_data);
void *Load_Alloc_Data(FileClass &file);
int32_t Translucent_Table_Size(int count);
void *Build_Translucent_Table(void const *palette, TLucentType const *control, int count, void *buffer);
void *Conquer_Build_Translucent_Table(void const *palette, TLucentType const *control, int count, void *buffer);

/* The three the file defines (the MSVC `...` in `Fatal` keeps its spelling). */
void *Small_Icon(void const *iconptr, int iconnum);
void Set_Window(int window, int x, int y, int w, int h);
void Fatal(char const *message, ...);

#endif
