// The `RawFileClass` base the `bfiofile` pre-pass stands in for.
//
// `REDALERT/BFIOFILE.CPP` is a buffered file object: it caches part of a disk
// file in RAM and commits the changes on `Close`. Its own logic is complete,
// but it is written against the *base's* raw primitives -- seven of its
// methods are qualified calls (`RawFileClass::Open`, `RawFileClass::Read`,
// `RawFileClass::Seek`, `RawFileClass::Write`, `RawFileClass::Close`,
// `RawFileClass::Set_Name`, `RawFileClass::Is_Available`) that reach the disk,
// and those bodies live in `RAWFILE.CPP` over the DOS file API
// (`_dos_open`, `_dos_read`, `lseek`, `filelength`), which is not in the
// closure.
//
// So the base is spelled here over stdio, member for member, from
// `RAWFILE.CPP`'s non-WIN32 branches. This is the same trimming
// `mixfilestub.h` applies to the archive reader and the `xstraw` pre-passes
// apply to the file variants: the module's own logic is untouched, and the
// harness compares the original C++ against the translation over the *same*
// stub on both sides.
//
// One detail is load-bearing rather than tidy. Every member here is
// **non-virtual and inline**. A virtual base member declared without a body
// makes cpp2rust emit nothing for it, which leaves the module's qualified
// calls dangling (`unreachable!`, or a call to a method that does not exist):
// measured, with the base's `Open` left virtual the translation lost it and
// seven call sites pointed at nothing. Made non-virtual and inline, cpp2rust
// emits it into `impl RawFileClass` *and* rewires the qualified calls at it,
// so `RawFileClass::Open(rights)` becomes `RawFileClass::Open_13(this, rights)`
// -- exactly the non-virtual dispatch the C++ makes.
//
// The cost is documented: with the base non-virtual, a call from inside the
// base's own body binds to the base rather than dispatching to the derived
// override. In the shipped tree that dispatch reaches `BufferIOFileClass`'s
// notion of openness; here the base's primitives use their own. The module does
// not drive those two apart -- it calls the base's primitives only when there
// is no buffer, where the two agree -- and both halves of the differential
// harness compile this same header.
#ifndef BFIOSTUB_H
#define BFIOSTUB_H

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

/* A file object is a file name, a rights word and a stream. The DOS headers
** spell the handle `int` with -1 for "empty"; stdio spells it `FILE *` with
** NULL for "empty", and the shipped code's only test is against `NULL_HANDLE`,
** so the shape carries. */
typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE		((FILE *)NULL)
typedef int32_t cnc_long;

class RawFileClass
{
	public:
		int Rights;
		int BiasStart;
		int BiasLength;

		RawFileClass(char const *filename);
		RawFileClass(void);
		RawFileClass(RawFileClass const & f);
		RawFileClass & operator = (RawFileClass const & f);
		~RawFileClass(void);

		// Every member below is non-virtual and inline, for the reason the
		// header's preamble gives: a virtual base member declared without a
		// body is not emitted, and the module's qualified calls need it.

		char const * File_Name(void) const { return (Filename); }
		// `RawFileClass::Set_Name`: free the old name if this object owns it,
		// then take a copy. The shipped member is `char const * const` and
		// re-assigns through a cast; here it is a plain member, which is the
		// only shape change in this stub.
		char const * Set_Name(char const *filename) {
			if (Filename != NULL && Allocated) {
				free((char *)Filename);
				Filename = NULL;
				Allocated = false;
			}
			if (filename == NULL) return (NULL);
			Bias(0);
			Filename = strdup(filename);
			if (Filename == NULL) {
				Error(ENOMEM, false, filename);
			}
			Allocated = true;
			return (Filename);
		}
		int Create(void) {
			Close();
			if (Open(WRITE)) {
				if (BiasLength != -1) {
					Seek(0, SEEK_SET);
				}
				Close();
				return (true);
			}
			return (false);
		}
		int Delete(void) {
			Close();
			if (!Filename) {
				Error(ENOENT, false);
			}
			for (;;) {
				if (!Is_Available()) {
					return (false);
				}
				if (remove(Filename) == -1) {
					if (errno == ENOENT) break;
					Error(errno, false, Filename);
					break;
				}
				break;
			}
			return (true);
		}
		// `RawFileClass::Is_Available`: an open file has already passed the
		// check; a forced check goes through `Open` so the file must exist;
		// otherwise a probe open. The shipped retry loop on a hard error has
		// no drive to remove here, so a failed probe simply reports false.
		int Is_Available(int forced=false) {
			if (Filename == NULL) return (false);
			if (Is_Open()) return (true);
			if (forced) {
				RawFileClass::Open(READ);
				RawFileClass::Close();
				return (true);
			}
			FILE * probe = fopen(Filename, "rb");
			if (probe == NULL) {
				if (errno == ENOENT) return (false);
				return (false);
			}
			fclose(probe);
			return (true);
		}
		int Is_Open(void) const { return (Handle != NULL_HANDLE); }
		int Open(char const *filename, int rights=READ) {
			Set_Name(filename);
			return (Open(rights));
		}
		int Open(int rights=READ) {
			Close();
			if (Filename == NULL) {
				Error(ENOENT, false);
			}
			Rights = rights;
			const char * mode = NULL;
			switch (rights) {
				default: return (false);
				case READ: mode = "rb"; break;
				case WRITE: mode = "wb"; break;
				case READ|WRITE: mode = "rb+"; break;
			}
			Handle = fopen(Filename, mode);
			if (Handle == NULL_HANDLE) {
				Error(errno, false, Filename);
				return (false);
			}
			// A biased file is positioned past the bias start.
			if (BiasStart != 0 || BiasLength != -1) {
				Seek(0, SEEK_SET);
			}
			return (true);
		}
		cnc_long Read(void *buffer, cnc_long size) {
			cnc_long bytesread = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(READ)) {
					return (0);
				}
				opened = true;
			}
			// A biased file has the requested read length limited to the bias
			// length of the file.
			if (BiasLength != -1) {
				int remainder = BiasLength - Seek(0);
				size = size < remainder ? size : remainder;
			}
			while (size) {
				cnc_long desired = size < 32000L ? size : 32000L;
				size_t actual = fread(buffer, 1, (size_t)desired, Handle);
				buffer = (char *)buffer + actual;
				bytesread += (cnc_long)actual;
				size -= (cnc_long)actual;
				if (actual != (size_t)desired) break;
			}
			if (opened) Close();
			return (bytesread);
		}
		cnc_long Seek(cnc_long pos, int dir=SEEK_CUR) {
			// A biased file exists only inside the bias range: the seek is
			// modified, and the double check at the end repositions when the
			// result falls outside it.
			if (BiasLength != -1) {
				switch (dir) {
					case SEEK_SET:
						if (pos > BiasLength) {
							pos = BiasLength;
						}
						pos += BiasStart;
						break;
					case SEEK_CUR:
						break;
					case SEEK_END:
						dir = SEEK_SET;
						pos += BiasStart + BiasLength;
						break;
				}
				cnc_long newpos = Raw_Seek(pos, dir) - BiasStart;
				if (newpos < 0) {
					newpos = Raw_Seek(BiasStart, SEEK_SET) - BiasStart;
				}
				if (newpos > BiasLength) {
					newpos = Raw_Seek(BiasStart + BiasLength, SEEK_SET) - BiasStart;
				}
				return (newpos);
			}
			return (Raw_Seek(pos, dir));
		}
		cnc_long Size(void) {
			if (BiasLength != -1) {
				return (BiasLength);
			}
			if (Is_Open()) {
				cnc_long pos = Raw_Seek(0, SEEK_CUR);
				cnc_long end = Raw_Seek(0, SEEK_END);
				Raw_Seek(pos, SEEK_SET);
				return (end);
			}
			FILE * probe = fopen(Filename, "rb");
			if (probe == NULL) {
				if (errno == ENOENT) return (0);
				return (0);
			}
			fseek(probe, 0, SEEK_END);
			cnc_long size = (cnc_long)ftell(probe);
			fclose(probe);
			return (size);
		}
		cnc_long Write(void const *buffer, cnc_long size) {
			cnc_long bytesread = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(WRITE)) {
					return (0);
				}
				opened = true;
			}
			while (size) {
				cnc_long desired = size < 32000L ? size : 32000L;
				size_t actual = fwrite(buffer, 1, (size_t)desired, Handle);
				buffer = (char *)buffer + actual;
				bytesread += (cnc_long)actual;
				size -= (cnc_long)actual;
				if (actual != (size_t)desired) {
					Error(ENOSPC, false, Filename);
					break;
				}
			}
			// Fixup the bias length if the write ran past it.
			if (BiasLength != -1) {
				if (Raw_Seek(0) > BiasStart + BiasLength) {
					BiasLength = Raw_Seek(0) - BiasStart;
				}
			}
			// The shipped write is the DOS `_dos_write`, which is unbuffered:
			// the bytes are on the media when the call returns. stdio's
			// `fwrite` only stages them, and the difference is observable --
			// the file's size through any other handle, and the probe opens
			// `Is_Available` and `Size` make. So the stream is flushed, which
			// is the one place this stub adds to what the shipped code did.
			fflush(Handle);
			if (opened) {
				Close();
			}
			return (bytesread);
		}
		void Close(void) {
			if (Is_Open()) {
				fclose(Handle);
				Handle = NULL_HANDLE;
			}
		}
		uint32_t Get_Date_Time(void) {
			return (0);
		}
		bool Set_Date_Time(uint32_t datetime) {
			(void)datetime;
			return (true);
		}
		// `RawFileClass::Error`'s shipped body is empty, so it is spelled as a
		// no-op. The calls it makes in the module are all error paths, and the
		// no-op is the whole of what the shipped function does.
		void Error(int error, int canretry = false, char const * filename=NULL) {
			(void)error; (void)canretry; (void)filename;
		}

		void Bias(int start, int length=-1) {
			if (start == 0) {
				BiasStart = 0;
				BiasLength = -1;
				return;
			}
			BiasLength = Size();
			BiasStart += start;
			if (length != -1) {
				BiasLength = BiasLength < length ? BiasLength : length;
			}
			BiasLength = BiasLength > 0 ? BiasLength : 0;
			if (Is_Open()) {
				Seek(0, SEEK_SET);
			}
		}
		HANDLE_TYPE Get_File_Handle(void) { return (Handle); }

	protected:
		cnc_long Transfer_Block_Size(void) { return (cnc_long)((unsigned)UINT_MAX)-16L; }
		cnc_long Raw_Seek(cnc_long pos, int dir=SEEK_CUR) {
			// A closed handle is the shipped `-1`: the error is reported and the
			// seek reports failure, rather than reaching a null stream.
			if (!Is_Open()) {
				Error(EBADF, false, Filename);
				return (-1);
			}
			if (fseek(Handle, (cnc_long)pos, dir) != 0) {
				Error(errno, false, Filename);
				return (-1);
			}
			return ((cnc_long)ftell(Handle));
		}

	private:
		HANDLE_TYPE Handle;
		char const * Filename;
		bool Allocated;
};

inline RawFileClass::RawFileClass(void) :
	Rights(READ),
	BiasStart(0),
	BiasLength(-1),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
}

inline RawFileClass::RawFileClass(char const * filename) :
	Rights(READ),
	BiasStart(0),
	BiasLength(-1),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
	Set_Name(filename);
}

inline RawFileClass::RawFileClass(RawFileClass const & f) :
	Rights(f.Rights),
	BiasStart(f.BiasStart),
	BiasLength(f.BiasLength),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
	if (f.Filename != 0) {
		Set_Name(f.Filename);
	}
}

inline RawFileClass & RawFileClass::operator = (RawFileClass const & f)
{
	if (this != &f) {
		Close();
		if (Filename != NULL && Allocated) {
			free((char *)Filename);
			Filename = NULL;
			Allocated = false;
		}
		Rights = f.Rights;
		BiasStart = f.BiasStart;
		BiasLength = f.BiasLength;
		if (f.Filename != 0) {
			Set_Name(f.Filename);
		}
	}
	return (*this);
}

inline RawFileClass::~RawFileClass(void)
{
	Close();
	if (Allocated && Filename) {
		free((char *)Filename);
		Filename = NULL;
		Allocated = false;
	}
}

#endif