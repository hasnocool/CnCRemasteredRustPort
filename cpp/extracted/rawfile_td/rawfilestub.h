#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The DOS file API `RAWFILE.CPP` drives, spelled over stdio.
//
// `TIBERIANDAWN/RAWFILE.CPP` is `RawFileClass`: the first class in the file chain
// that actually performs I/O. Its non-Win32 branches call the DOS file API --
// `_dos_open`, `_dos_creat`, `_dos_read`, `_dos_write`, `_dos_close`,
// `_dos_getftime`, `_dos_setftime`, `filelength`, `lseek`, and the
// `Hard_Error_Occured` critical-error flag. None of them exists on this host, so
// they are spelled here, member for member, over the C library's own stream
// calls -- the same trimming `bfiostub.h` applies to the same class for the
// `bfiofile` slice, and `mixfilestub.h` applies to the archive reader.
//
// The handle is the `FILE *` the shipped code treats as an opaque `int`: the
// only operation the module performs on the handle itself is the comparison
// against `NULL_HANDLE` (`Is_Open`), which carries unchanged. The two
// `_dos_*ftime` calls have no stdio spelling, so they route at the crate's
// `cnc_dos_getftime`/`cnc_dos_setftime` (implemented in `rust/cnc_rawfile_td` and
// linked into the harness): both halves of a differential test therefore read
// and write the same DOS date/time word, which is what the module's logic
// branches on.
//
// Three DOS-only pieces have no stdio equivalent and are documented rather than
// hidden:
//
//   * the share mode (`SH_DENYNO`/`SH_DENYWR`) -- advisory locking has no
//     portable spelling, so the bits are zero and the open ignores them;
//   * the critical-error flag `Hard_Error_Occured` -- there is no such signal
//     here, so the flag stays zero and the retry loops it guards never spin;
//   * `_dos_read`'s error return -- a stream read cannot distinguish a hard
//     error from end of file, so it reports success and the module's
//     `actual != desired` test ends the loop, which is the branch the shipped
//     code takes at end of file.
//
// `errno` is the C library's thread-local one, and `RAWFILE.CPP` both reads and
// writes it. The translation cannot name it, so the stub owns the slot the
// module uses (`cnc_errno_slot`) and the helpers copy the C library's value into
// it when a call fails. The macro is installed after the helpers, so their own
// reads of `errno` are the real ones.
#ifndef RAWFILESTUB_H
#define RAWFILESTUB_H

#include <errno.h>
#include <limits.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define	READ		1
#define	WRITE		2

#define	SEEK_CUR	1
#define	SEEK_END	2
#define	SEEK_SET	0

/* DOS open flags and share modes. The share mode has no stdio spelling; the
** open flags select the mode string. */
#define	O_RDONLY	0
#define	O_RDWR		2
#define	O_CREAT		64
#define	SH_DENYNO	0
#define	SH_DENYWR	0

typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE	((FILE *)NULL)

/* The slot the module's `errno` names. A failed helper copies the C library's
** value into it; see the note above. */
static int cnc_errno_slot;

/* The DOS critical-error flag. Nothing under stdio raises it, so it stays
** zero -- the same "no drive to remove here" trim `bfiostub.h` documents. */
static short Hard_Error_Occured;

static inline int _dos_open(char const * name, int flags, HANDLE_TYPE * out)
{
	if (flags & O_CREAT) {
		/* `O_RDWR|O_CREAT`: open an existing file for update, create it when
		** it is missing. `r+b` is the first; `w+b` creates without the shipped
		** code's truncation, which the DOS flag does not request. */
		*out = fopen(name, "r+b");
		if (*out == NULL) {
			*out = fopen(name, "w+b");
		}
	} else {
		*out = fopen(name, "rb");
	}
	if (*out == NULL) {
		cnc_errno_slot = errno;
		return (1);
	}
	return (0);
}

static inline int _dos_creat(char const * name, int, HANDLE_TYPE * out)
{
	*out = fopen(name, "wb");
	if (*out == NULL) {
		cnc_errno_slot = errno;
		return (1);
	}
	return (0);
}

static inline int _dos_read(HANDLE_TYPE handle, void * buffer, unsigned count,
	unsigned * actual)
{
	*actual = (unsigned)fread(buffer, 1, (size_t)count, handle);
	return (0);
}

static inline int _dos_write(HANDLE_TYPE handle, void const * buffer,
	unsigned count, unsigned * actual)
{
	*actual = (unsigned)fwrite(buffer, 1, (size_t)count, handle);
	if (*actual != count) {
		cnc_errno_slot = errno;
		return (1);
	}
	return (0);
}

static inline int _dos_close(HANDLE_TYPE handle)
{
	return (fclose(handle));
}

static inline int32_t filelength(HANDLE_TYPE handle)
{
	int32_t here = (int32_t)ftell(handle);
	int32_t end;
	if (here < 0) {
		return (-1);
	}
	if (fseek(handle, 0, SEEK_END) != 0) {
		return (-1);
	}
	end = (int32_t)ftell(handle);
	fseek(handle, (cnc_long)here, SEEK_SET);
	return (end);
}

static inline int32_t lseek(HANDLE_TYPE handle, int32_t pos, int dir)
{
	if (fseek(handle, (cnc_long)pos, dir) != 0) {
		return (-1);
	}
	return ((int32_t)ftell(handle));
}

/* The two DOS date/time calls route at the crate's implementation: stdio has
** no file-time call, and the crate's version is the same on both halves of the
** differential harness. */
extern "C" int cnc_dos_getftime(HANDLE_TYPE handle, unsigned short * date,
	unsigned short * time);
extern "C" int cnc_dos_setftime(HANDLE_TYPE handle, unsigned short date,
	unsigned short time);

static inline int _dos_getftime(HANDLE_TYPE handle, unsigned short * date,
	unsigned short * time)
{
	return (cnc_dos_getftime(handle, date, time));
}

static inline int _dos_setftime(HANDLE_TYPE handle, unsigned short date,
	unsigned short time)
{
	return (cnc_dos_setftime(handle, date, time));
}

/* From here on, the module's `errno` is the stub's slot. */
#undef errno
#define	errno	cnc_errno_slot

#endif
