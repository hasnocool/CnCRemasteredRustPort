// The file layer the `xstraw`/`xpipe` pre-passes stand in for.
//
// `REDALERT/XSTRAW.CPP` and `REDALERT/XPIPE.CPP` are four classes: a
// `BufferStraw`/`BufferPipe` over an in-memory `Buffer`, and a
// `FileStraw`/`FilePipe` over a `FileClass`. The `Buffer` halves are already
// inside every straw/pipe closure in this repository; the `File` halves were
// dropped, because `wwfile.h`'s `FileClass` is a pure abstract base whose
// members have no bodies anywhere in the closure -- the original E0038 blocker.
//
// `RAMFileClass` proved the shape that reopens it: a complete `FileClass`
// implementation with no operating system in it. This stub is that, spelled over
// stdio, member for member from `RAWFileClass`'s six file members. It is the
// same trimming `mixfilestub.h` applies to the archive reader and `bfiostub.h`
// applies to the buffered file object.
//
// The one property that is load-bearing rather than tidy: **every member is
// non-virtual and inline.** A virtual base member declared without a body makes
// cpp2rust emit nothing for it, which leaves the module's calls through the
// `FileClass *` pointer dangling -- measured on `bfiofile`, where seven call
// sites pointed at a definition that did not exist. Made non-virtual, cpp2rust
// emits them into the base's own impl, and `File->Read(...)` keeps a spelling
// that resolves.
//
// Both halves of the differential harness compile the same extraction, so what
// is compared is `BufferStraw`/`FileStraw`/`BufferPipe`/`FilePipe`'s own logic,
// with the file layer shared.
#ifndef XSTUB_H
#define XSTUB_H

#include <errno.h>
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

/* A file object is a file name, a rights word and a stream. */
typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE		((FILE *)NULL)
typedef int32_t cnc_long;

class FileClass
{
	public:
		int Rights;

		FileClass(char const *filename);
		FileClass(void);
		virtual ~FileClass(void);

		// Every member below is non-virtual and inline, for the reason the
		// preamble gives.
		char const * File_Name(void) const { return (Filename); }
		char const * Set_Name(char const *filename) {
			if (Filename != NULL && Allocated) {
				free((char *)Filename);
				Filename = NULL;
				Allocated = false;
			}
			if (filename == NULL) return (NULL);
			Filename = strdup(filename);
			if (Filename == NULL) {
				Error(ENOMEM, false, filename);
			}
			Allocated = true;
			return (Filename);
		}
		int Is_Available(int forced=false) {
			if (Filename == NULL) return (false);
			if (Is_Open()) return (true);
			if (forced) {
				Open(READ);
				Close();
				return (true);
			}
			FILE * probe = fopen(Filename, "rb");
			if (probe == NULL) {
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
		cnc_long Size(void) {
			if (!Is_Open()) {
				if (Filename == NULL) return (0);
				FILE * probe = fopen(Filename, "rb");
				if (probe == NULL) return (0);
				fseek(probe, 0, SEEK_END);
				cnc_long size = (cnc_long)ftell(probe);
				fclose(probe);
				return (size);
			}
			cnc_long pos = Seek(0, SEEK_CUR);
			cnc_long end = Seek(0, SEEK_END);
			Seek(pos, SEEK_SET);
			return (end);
		}
		cnc_long Write(void const *buffer, cnc_long size) {
			cnc_long byteswritten = 0;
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
				byteswritten += (cnc_long)actual;
				size -= (cnc_long)actual;
				if (actual != (size_t)desired) {
					Error(ENOSPC, false, Filename);
					break;
				}
			}
			// The shipped DOS write is unbuffered: the bytes are on the media
			// when the call returns. stdio's `fwrite` only stages them, and the
			// difference is observable through any other handle -- which is what
			// `FileStraw` does when it opens, reads and closes.
			fflush(Handle);
			if (opened) Close();
			return (byteswritten);
		}
		void Close(void) {
			if (Is_Open()) {
				fclose(Handle);
				Handle = NULL_HANDLE;
			}
		}
		uint32_t Get_Date_Time(void) { return (0); }
		bool Set_Date_Time(uint32_t datetime) { (void)datetime; return (true); }
		// `RawFileClass::Error`'s shipped body is empty, so it is a no-op.
		void Error(int error, int canretry = false, char const * filename=NULL) {
			(void)error; (void)canretry; (void)filename;
		}
		// `Bias`: the offset the reader's own view starts from.
		void Bias(cnc_long bias) { BiasStart += bias; }

		int BiasStart;

	private:
		HANDLE_TYPE Handle;
		char const * Filename;
		bool Allocated;
};

inline FileClass::FileClass(void) :
	Rights(READ),
	BiasStart(0),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
}

inline FileClass::FileClass(char const * filename) :
	Rights(READ),
	BiasStart(0),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
	Set_Name(filename);
}

inline FileClass::~FileClass(void)
{
	Close();
	if (Allocated && Filename) {
		free((char *)Filename);
		Filename = NULL;
		Allocated = false;
	}
}

#endif