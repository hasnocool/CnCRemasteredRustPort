// The file layer the `MixFileClass` pre-pass stands in for.
//
// `REDALERT/MIXFILE.CPP` reads the archive through `FileStraw`, which in turn
// uses six members of the file object it is given. The shipped instantiation is
// `MixFileClass<CCFileClass>`, and `CCFileClass` is the top of a four-level
// concrete-inheritance chain (`RawFileClass -> BufferIOFileClass -> CDFileClass
// -> CCFileClass`) whose `Open`/`Read`/`Seek` are the Win32 file API -- the
// concrete-inheritance blocker.
//
// So the module is instantiated over the POSIX equivalent of those members plus
// the straw that reads through them. This is the same trimming the `xstraw`
// pre-passes apply to the `File` variants of the straw families: the archive
// parsing, which is the module, is untouched, and the harness compares the
// original C++ against the translation over the *same* stub object on both
// sides.
#ifndef MIXFILESTUB_H
#define MIXFILESTUB_H

#include <ctype.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t cnc_long;

#include "straw.h"

/// The six file members `FileStraw` uses, over POSIX.
class FileStub {
	public:
		FileStub(char const *filename) : Handle(0), Bias_(0), BiasStart(0), Error_(0) {
			Name = filename ? strdup(filename) : 0;
			if (filename) Handle = fopen(filename, "rb");
		}
		~FileStub(void) { if (Handle) fclose((FILE *)Handle); free(Name); }
		char const * File_Name(void) const { return Name; }
		bool Is_Open(void) const { return Handle != 0; }
		bool Is_Available(void) const { return Handle != 0; }
		bool Open(char const *filename, int) {
			if (Handle) fclose((FILE *)Handle);
			Handle = fopen(filename, "rb");
			return Handle != 0;
		}
		int Read(void * source, int slen) {
			if (!Handle || !source || slen < 1) return 0;
			return (int)fread(source, 1, (size_t)slen, (FILE *)Handle);
		}
		void Close(void) { if (Handle) { fclose((FILE *)Handle); Handle = 0; } }
		/// `RawFileClass::Seek(pos, whence)`: with `SEEK_SET` it positions, and
		/// with `SEEK_CUR` it reports where the stream sits -- which is what the
		/// MIX reader uses it for (`DataStart` is derived from the current
		/// position after the header has been read).
		cnc_long Seek(cnc_long pos, int whence) {
			if (!Handle) return -1;
			if (whence != 1 /* SEEK_CUR */) {
				if (fseek((FILE *)Handle, pos, 0) != 0) return -1;
			}
			return (cnc_long)ftell((FILE *)Handle);
		}
		/// Bytes the header occupies: `RawFileClass::Bias(long)`, the offset the
		/// reader's own view starts from. The shipped `mixfile.cpp` reads
		/// `file.BiasStart` as a *member*, because `RawFileClass` declares it
		/// that way; the stub spells it the same way so the module is untouched.
		/// The original accumulates the bias and positions the stream at it
		/// ("biased files must be positioned past the bias start position"), so
		/// this one does too -- an offset that is only *recorded* would leave the
		/// data read starting at the header instead of the data section.
		void Bias(cnc_long bias) {
			BiasStart += bias;
			if (Handle) fseek((FILE *)Handle, BiasStart, SEEK_SET);
		}
		cnc_long BiasStart;
		/// The last error, the way `RawFileClass::Error(int)` records it.
		void Error(int code) { Error_ = code; }
	private:
		cnc_long Bias_;
		int Error_;
	private:
		void * Handle;
		char * Name;
		FileStub(FileStub const &);
		FileStub & operator = (FileStub const &);
};

/// The shipped `FileStraw`, spelled over the stub file object.
class FileStubStraw : public Straw {
	public:
		FileStubStraw(FileStub & file) : File(&file), HasOpened(false) {}
		virtual ~FileStubStraw(void) {
			if (File && HasOpened) { File->Close(); File = 0; }
		}
		virtual int Get(void * source, int slen) {
			if (File && source != NULL && slen > 0) {
				if (!File->Is_Open()) {
					HasOpened = true;
					if (!File->Is_Available()) return(0);
					if (!File->Open(File->File_Name(), 0)) return(0);
				}
				return File->Read(source, slen);
			}
			return(0);
		}
	private:
		FileStub * File;
		bool HasOpened;
		FileStubStraw(FileStubStraw & rvalue);
		FileStubStraw & operator = (FileStubStraw const & pipe);
};

/// The path-length macros and the CRT path helpers the dropped DOS headers
/// declared. `_splitpath`/`_makepath` keep the module's own logic (split a name
/// into its parts and rebuild it) intact.
#define _MAX_PATH 260
/// `_SH_DENY..` mode bits the DOS headers declared; `READ` is all the module
/// asks for.
#define READ 0

/// `Calculate_CRC`, which `INIT.CPP` defines over `CRCEngine` and `mixfile.cpp`
/// calls with the upper-cased name.
#include "crc.h"
extern "C" cnc_long Calculate_CRC(void const * buffer, cnc_long len) {
	return CRCEngine()(buffer, (int)len);
}
/// `strupr`, MSVC's in-place upper-case string. The shipped module passes its
/// *result* straight to `Calculate_CRC`, which only works because MSVC's
/// `strupr` returns the pointer (a Microsoft extension) -- so this one does too.
inline char * strupr(char * s) {
	for (char * p = s; *p; p++) *p = (char)toupper((unsigned char)*p);
	return s;
}
#define _MAX_FNAME 64
#define _MAX_EXT 32
#define stricmp strcasecmp

inline void _splitpath(char const * path, char *, char *, char * name, char * ext) {
	name[0] = ext[0] = '\0';
	char const * base = path;
	for (char const * p = path; *p; p++) {
		if (*p == '/' || *p == '\\') base = p + 1;
	}
	char const * dot = 0;
	for (char const * p = base; *p; p++) {
		if (*p == '.') dot = p;
	}
	size_t stem = dot ? (size_t)(dot - base) : strlen(base);
	if (stem > _MAX_FNAME - 1) stem = _MAX_FNAME - 1;
	memcpy(name, base, stem);
	name[stem] = '\0';
	if (dot) {
		strncpy(ext, dot, _MAX_EXT - 1);
		ext[_MAX_EXT - 1] = '\0';
	}
}

inline void _makepath(char * path, char const *, char const *, char const * name,
		char const * ext) {
	path[0] = '\0';
	strncat(path, name, _MAX_PATH - 1);
	if (ext && ext[0]) {
		strncat(path, ext, _MAX_PATH - strlen(path) - 1);
	}
}

#endif // MIXFILESTUB_H