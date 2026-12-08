// Win32 shim: <direct.h>
//
// The directory half of the MSVCRT, mapped onto POSIX mkdir/rmdir/chdir.

#ifndef CNC_SHIM_DIRECT_H
#define CNC_SHIM_DIRECT_H

#include <cstddef>

#ifdef __cplusplus
extern "C" {
#endif

int _mkdir(const char *path);
int _rmdir(const char *path);
char *_getcwd(char *buffer, size_t maxlen);
int _chdir(const char *path);
int _chdrive(int drive);
int _getdrive(void);

#ifdef __cplusplus
}
#endif

#endif
