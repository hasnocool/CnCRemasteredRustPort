// The `BufferIOFileClass` base the `cdfile` pre-pass stands in for.
//
// `REDALERT/CDFILE.CPP` is `CDFileClass`: the file object that searches a list
// of directories for a name before the base's plain open. The shipped class
// derives from `BufferIOFileClass` (`BFIOFILE.H`, translated as `cnc_bfiofile`)
// whose members live in `BFIOFILE.CPP`, a different unit.
//
// Measured with `tools/measure_units.py --defines shipped`: the unit is
// **158 own live lines** and its classes are `BufferIOFileClass` (the base) and
// `CDFileClass` (its own). The base's logic is not this unit's; only five of
// its members are reached -- `Set_Name`, `Is_Available`, `File_Name`,
// `Open(int)` and `Close` -- plus its `Error` hook. Those are spelled here over
// stdio, from `BFIOFILE.CPP`'s non-buffered path (`UseBuffer` false, which is
// the state a search probe is in), and every one is **non-virtual and inline**
// for the reason `bfiostub.h` records: a virtual base member declared without a
// body is not emitted, and the module's five qualified `BufferIOFileClass::`
// calls would point at nothing. Made non-virtual they are emitted into
// `impl BufferIOFileClass`, and the module's own overrides land beside them.
//
// What the trimming costs, documented rather than hidden:
//
// * the base carries no buffer, so there is no `Cache`/`Commit`/`Free` here.
//   `CDFileClass` never caches: its own logic is name search, and the shipped
//   search only asks the base whether a name is available.
// * `Is_Available` is the raw probe: an open handle or a successful `fopen`,
//   which is what `BFIOFILE.CPP` does when `UseBuffer` is false.
// * `Error` in `RAWFILE.CPP` is empty under `WIN32`; here it is a no-op with
//   the same signature.
//
// Both halves of the differential harness compile this same header, so what is
// compared is `CDFileClass`'s own path search.
#ifndef CDFILESTUB_H
#define CDFILESTUB_H

#include <errno.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define READ 1
#define WRITE 2
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2

/* `DEFINES.H`'s spellings, which the shipped unit reads. */
#define TRUE 1
#define FALSE 0

/* `MAX_PATH` from the DOS/Win32 headers; `_MAX_PATH` is the same 260. */
#define MAX_PATH 260
#define _MAX_PATH 260

/* `__cdecl` on this host's calling convention is a no-op. */
#define cdecl

typedef int32_t cnc_long;

/* `CDFILE.CPP` declares `extern int Get_CD_Index(int, int)` and calls it when
** a `?:` search path is substituted with the current CD drive. The CD probe is
** the harness's input, so the call reports into the stub state the Rust
** translation shares (the same table `cnc_cdfile_*` is defined in). */
#ifdef __cplusplus
extern "C" {
#endif
int cnc_cdfile_get_cd_index(int cd_drive, int timeout);
#ifdef __cplusplus
}
#endif

static inline int Get_CD_Index(int cd_drive, int timeout) {
	return cnc_cdfile_get_cd_index(cd_drive, timeout);
}

/* The reached slice of `BFIOFILE.H`'s `BufferIOFileClass`, over stdio. */
class BufferIOFileClass
{
	public:
		int Rights;
		char *Filename;
		FILE *Handle;

		BufferIOFileClass(void) {
			Rights = 0;
			Filename = NULL;
			Handle = NULL;
		}
		BufferIOFileClass(char const *filename) {
			Rights = 0;
			Filename = NULL;
			Handle = NULL;
			Set_Name(filename);
		}
		~BufferIOFileClass(void) {
			Close();
			if (Filename != NULL) {
				free(Filename);
				Filename = NULL;
			}
		}

		/* `BFIOFILE.CPP`: the base's name setter, overriding the raw one. */
		char const * Set_Name(char const *filename) {
			Close();
			if (Filename != NULL) {
				free(Filename);
				Filename = NULL;
			}
			if (filename == NULL) return (NULL);
			Filename = strdup(filename);
			return (Filename);
		}

		char const * File_Name(void) const { return (Filename); }
		int Is_Open(void) const { return (Handle != NULL); }

		/* `BFIOFILE.CPP`'s `Is_Available` when no buffer is in use: the raw
		** probe. */
		int Is_Available(int forced=false) {
			if (Filename == NULL) return (false);
			if (Is_Open()) return (true);
			(void)forced;
			FILE * probe = fopen(Filename, "rb");
			if (probe == NULL) return (false);
			fclose(probe);
			return (true);
		}

		/* `BFIOFILE.CPP`'s `Open(int)` with no cache: the raw open. */
		int Open(int rights=READ) {
			Close();
			if (Filename == NULL) {
				Error(ENOENT, false);
				return (false);
			}
			Rights = rights;
			char const * mode = NULL;
			switch (rights) {
				default: return (false);
				case READ: mode = "rb"; break;
				case WRITE: mode = "wb"; break;
				case READ|WRITE: mode = "rb+"; break;
			}
			Handle = fopen(Filename, mode);
			if (Handle == NULL) {
				Error(errno, false, Filename);
				return (false);
			}
			return (true);
		}

		void Close(void) {
			if (Handle != NULL) {
				fclose(Handle);
				Handle = NULL;
			}
		}

		void Error(int error, bool can_retry, char const *filename=NULL) {
			(void)error;
			(void)can_retry;
			(void)filename;
		}
};

#endif
