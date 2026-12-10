// Closure TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP needs, narrowed to the reached slice
// with shipped spellings (GBUFFER.H, wwstd.h via win32shim windows.h).
// The unit defines exactly the five globals declared here; no functions.
#ifndef BUFFGLBL_W32_TD_H
#define BUFFGLBL_W32_TD_H
#include <windows.h>
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

class GraphicViewPortClass;

extern BOOL (*GVPC_Blit_to_VVPC_Func)(void *, void *, int, int, int, int, int, int, BOOL);
extern BOOL (*GVPC_Scale_To_VVPC)(void *, void *, int, int, int, int, int, int, int, int, BOOL, char *);
extern GraphicViewPortClass *LogicPage;
extern BOOL IconCacheAllowed;
extern void (*Gbuffer_Focus_Loss_Function)(void);

#endif
