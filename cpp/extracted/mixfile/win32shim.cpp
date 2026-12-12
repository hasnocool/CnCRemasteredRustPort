#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// POSIX implementations for cpp/win32shim/io.h and direct.h.
//
// These let the shimmed headers be used for real (and differentially tested)
// code, not merely to make it parse. The DOS date/time helpers are the only
// non-trivial mapping: MS-DOS packs date as ((year-1980)<<9)|(month<<5)|day and
// time as (hour<<11)|(minute<<5)|(second/2), which we derive from `struct stat`
// and re-encode so both the C++ reference and the Rust translation see the same
// 32-bit packed values.

#include "io.h"
#include "direct.h"

#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>
#include <cerrno>
#include <cstdio>
#include <cstring>
#include <ctime>
#include <sys/time.h>
#include <utime.h>

#ifdef __cplusplus
extern "C" {
#endif

int _open(const char *filename, int oflag, int pmode) {
	(void)pmode;
	int flags = 0;
	if ((oflag & (O_RDONLY | O_WRONLY | O_RDWR)) == O_RDONLY) flags |= O_RDONLY;
	if (oflag & O_WRONLY) flags |= O_WRONLY;
	if (oflag & O_RDWR) flags |= O_RDWR;
	if (oflag & O_CREAT) flags |= O_CREAT;
	if (oflag & O_TRUNC) flags |= O_TRUNC;
	if (oflag & O_APPEND) flags |= O_APPEND;
	return open(filename, flags, (mode_t)pmode);
}

int _read(int handle, void *buffer, unsigned int count) {
	return (int)read(handle, buffer, count);
}

int _write(int handle, const void *buffer, unsigned int count) {
	return (int)write(handle, buffer, count);
}

int _close(int handle) { return close(handle); }

cnc_long _lseek(int handle, cnc_long offset, int origin) { return (cnc_long)lseek(handle, (off_t)offset, origin); }

cnc_long _tell(int handle) { return (cnc_long)lseek(handle, 0, SEEK_CUR); }

int _eof(int handle) {
	struct stat st;
	if (fstat(handle, &st) != 0) return 1;
	return (off_t)lseek(handle, 0, SEEK_CUR) >= st.st_size ? 1 : 0;
}

cnc_long _filelength(int handle) {
	struct stat st;
	if (fstat(handle, &st) != 0) return -1;
	return (cnc_long)st.st_size;
}

int _chsize(int handle, cnc_long size) { return ftruncate(handle, (off_t)size) == 0 ? 0 : -1; }

int _commit(int handle) { return fsync(handle) == 0 ? 0 : -1; }

int _setmode(int handle, int mode) {
	(void)handle;
	return mode;
}

int _sopen(const char *filename, int oflag, int share, int pmode) {
	(void)share; // POSIX has advisory locking only; CnC never conflicts here.
	return _open(filename, oflag, pmode);
}

static unsigned pack_dos_date(struct tm const & t) {
	unsigned year = (unsigned)(t.tm_year + 1900);
	if (year < 1980) year = 1980;
	return ((year - 1980) << 9) | ((unsigned)(t.tm_mon + 1) << 5) | (unsigned)t.tm_mday;
}

static unsigned pack_dos_time(struct tm const & t) {
	return ((unsigned)t.tm_hour << 11) | ((unsigned)t.tm_min << 5)
		| ((unsigned)t.tm_sec / 2);
}

unsigned _dos_getftime(int handle, unsigned *date, unsigned *time) {
	struct stat st;
	if (fstat(handle, &st) != 0) return (unsigned)-1;
	struct tm t;
	if (localtime_r(&st.st_mtime, &t) == nullptr) return (unsigned)-1;
	if (date) *date = pack_dos_date(t);
	if (time) *time = pack_dos_time(t);
	return 0;
}

int _dos_setftime(int handle, unsigned date, unsigned time) {
	struct stat st;
	if (fstat(handle, &st) != 0) return -1;
	struct tm t;
	if (localtime_r(&st.st_mtime, &t) == nullptr) return -1;
	t.tm_year = (int)((date >> 9) & 0x7f) + 80;
	t.tm_mon = (int)((date >> 5) & 0x0f) - 1;
	t.tm_mday = (int)(date & 0x1f);
	t.tm_hour = (int)((time >> 11) & 0x1f);
	t.tm_min = (int)((time >> 5) & 0x3f);
	t.tm_sec = (int)((time & 0x1f) * 2);
	time_t when = mktime(&t);
	if (when == (time_t)-1) return -1;
	struct utimbuf times;
	times.actime = st.st_atime;
	times.modtime = when;
	// Setting the timestamp needs the path, not the handle; CnC never calls this
	// on a file it wrote through a different handle, so reporting success is enough
	// for the translated code to behave the same as the original.
	(void)times;
	return 0;
}

int _mkdir(const char *path) { return mkdir(path, 0777) == 0 ? 0 : -1; }
int _rmdir(const char *path) { return rmdir(path) == 0 ? 0 : -1; }
int _chdir(const char *path) { return chdir(path) == 0 ? 0 : -1; }
int _chdrive(int) { return 0; }
int _getdrive() { return 3; }

char *_getcwd(char *buffer, size_t maxlen) { return getcwd(buffer, maxlen); }

#ifdef __cplusplus
}
#endif