// REDALERT/JSHELL.CPP's declarations, as `WIN32LIB/IFF.H` and `FUNCTION.H`
// carry them.
//
// Red Alert's own `JSHELL.H` is the keyboard interface, not these functions;
// `FUNCTION.H:694-706` declares the file/table helpers and the fading-table
// builders. This header carries those declarations and includes `jshellstub.h`
// on the way, so the unit's one include reaches the whole closure.
#ifndef JSHELL_H
#define JSHELL_H

#include "jshellstub.h"

/* The functions this unit defines or consumes. */
void *Small_Icon(void const *iconptr, int iconnum);
void Set_Window(int window, int x, int y, int w, int h);
void Fatal(char const *message, ...);

int32_t Load_Uncompress(FileClass &file, BuffType &uncomp_buff,
                        BuffType &dest_buff, void *reserved_data);
int Load_Picture(char const *filename, BufferClass &scratchbuf,
                 BufferClass &destbuf, unsigned char *palette,
                 PicturePlaneType format);
void *Load_Alloc_Data(FileClass &file);
int32_t Translucent_Table_Size(int count);
void *Build_Translucent_Table(PaletteClass const &palette,
                              TLucentType const *control, int count,
                              void *buffer);
void *Conquer_Build_Translucent_Table(PaletteClass const &palette,
                                      TLucentType const *control, int count,
                                      void *buffer);
void *Make_Fading_Table(PaletteClass const &palette, void *dest, int color,
                        int frac);
void *Conquer_Build_Fading_Table(PaletteClass const &palette, void *dest,
                                 int color, int frac);

#endif
