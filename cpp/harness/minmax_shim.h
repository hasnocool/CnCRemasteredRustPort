/* minmax_shim.h -- force-included (`-include cpp/harness/minmax_shim.h`)
** for the RA dialog/msgbox harness entries in run.sh.
**
** The shipped REDALERT/DIALOG.CPP and REDALERT/MSGBOX.CPP call unqualified
** `min`/`max`, which the shipped build took from windows.h. The extracted
** stubs (dialogstub.h, msgboxstub.h) do not define them (msgboxstub.h
** defines `max` only), and cpp/win32shim's windows.h has no min/max macros,
** so the RA units do not compile standalone. This shim supplies the same
** macros the shipped build saw. Guarded so a stub definition wins. */
#ifndef HARNESS_MINMAX_SHIM_H
#define HARNESS_MINMAX_SHIM_H

#ifndef min
#define min(a, b) (((a) < (b)) ? (a) : (b))
#endif
#ifndef max
#define max(a, b) (((a) > (b)) ? (a) : (b))
#endif

#endif /* HARNESS_MINMAX_SHIM_H */
