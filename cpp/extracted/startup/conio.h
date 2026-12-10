// Minimal <conio.h> for the extraction: STARTUP.CPP includes it but the
// shipped WIN32 build reaches only getch() in compiled-out branches.
#ifndef CNC_STARTUP_CONIO_H
#define CNC_STARTUP_CONIO_H
#ifdef __cplusplus
extern "C" {
#endif
int getch(void);
#ifdef __cplusplus
}
#endif
#endif
