// Win32 shim: <io.h>
//
// CnC includes this from `wwfile.h` and uses it from `rawfile.cpp` and
// `dibfile.cpp`. It is the low-level file-descriptor half of the MSVCRT: the
// `_open` family plus the DOS date/time helpers. Everything here maps onto
// POSIX (`open`, `lseek`, `fstat`), so the shim is usable for real code, not
// just for parsing.
//
// Only the members CnC actually names are declared; adding more is a
// mechanical extension.

#ifndef CNC_SHIM_IO_H
#define CNC_SHIM_IO_H

#include <sys/types.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>

#ifdef __cplusplus
extern "C" {
#endif

// --- File modes -----------------------------------------------------------
#ifndef O_RDONLY
#define O_RDONLY 0x0000
#endif
#ifndef O_WRONLY
#define O_WRONLY 0x0001
#endif
#ifndef O_RDWR
#define O_RDWR 0x0002
#endif
#ifndef O_CREAT
#define O_CREAT 0x0100
#endif
#ifndef O_TRUNC
#define O_TRUNC 0x0200
#endif
#ifndef O_APPEND
#define O_APPEND 0x0800
#endif
#ifndef O_BINARY
#define O_BINARY 0x8000
#endif
#ifndef O_TEXT
#define O_TEXT 0x4000
#endif

// --- Share modes (open with _sopen) ---------------------------------------
#ifndef SH_DENYNO
#define SH_DENYNO 0x40
#endif
#ifndef SH_DENYRD
#define SH_DENYRD 0x41
#endif
#ifndef SH_DENYWR
#define SH_DENYWR 0x42
#endif
#ifndef SH_DENYRW
#define SH_DENYRW 0x43
#endif

// MSVCRT spells these without the leading underscore.
typedef long _off_t;
typedef long long __int64_io;

int _open(const char *filename, int oflag, int pmode = 0);
int _wopen(const unsigned short *filename, int oflag, int pmode = 0);
int _read(int handle, void *buffer, unsigned int count);
int _write(int handle, const void *buffer, unsigned int count);
int _close(int handle);
long _lseek(int handle, long offset, int origin);
long _tell(int handle);
int _eof(int handle);
long _filelength(int handle);
int _chsize(int handle, long size);
int _commit(int handle);
int _setmode(int handle, int mode);
int _sopen(const char *filename, int oflag, int share, int pmode = 0);

// --- DOS date/time, backed by POSIX fstat/utime ---------------------------
typedef struct _dosdate_t {
    unsigned char day;
    unsigned char month;
    unsigned short year;
    unsigned char dayofweek;
} _dosdate_t;

typedef struct _dostime_t {
    unsigned char hour;
    unsigned char minute;
    unsigned char second;
    unsigned char hsecond;
} _dostime_t;

unsigned _dos_getftime(int handle, unsigned *date, unsigned *time);
int _dos_setftime(int handle, unsigned date, unsigned time);

#ifdef __cplusplus
}
#endif

#endif // CNC_SHIM_IO_H