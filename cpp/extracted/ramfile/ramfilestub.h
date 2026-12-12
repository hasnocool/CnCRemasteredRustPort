#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The `FileClass` ABC this attempt stands in for.
//
// `wwfile.h`'s `FileClass` is a pure abstract base with **no data members** --
// exactly the case the feasibility note records as the one cpp2rust flattens
// (the methods land on the derived type and the vestigial `unsafe impl` marker
// is dropped by the normaliser). It is spelled here, whole and unchanged except
// for the `READ`/`WRITE`/`SEEK_*` constants the DOS headers supplied, so both
// halves of a differential test compile the same ABC.
#ifndef RAMFILESTUB_H
#define RAMFILESTUB_H

#include <stddef.h>	// NULL

#define	READ		1
#define	WRITE		2

#define	SEEK_CUR	1
#define	SEEK_END	2
#define	SEEK_SET	0

class FileClass
{
	public:
		virtual ~FileClass(void) {};
		virtual char const * File_Name(void) const = 0;
		virtual char const * Set_Name(char const *filename) = 0;
		virtual int Create(void) = 0;
		virtual int Delete(void) = 0;
		virtual int Is_Available(int forced=false) = 0;
		virtual int Is_Open(void) const = 0;
		virtual int Open(char const *filename, int rights=READ) = 0;
		virtual int Open(int rights=READ) = 0;
		virtual cnc_long Read(void *buffer, cnc_long size) = 0;
		virtual cnc_long Seek(cnc_long pos, int dir=SEEK_CUR) = 0;
		virtual cnc_long Size(void) = 0;
		virtual cnc_long Write(void const *buffer, cnc_long size) = 0;
		virtual void Close(void) = 0;
		virtual cnc_ulong Get_Date_Time(void) {return(0);}
		virtual bool Set_Date_Time(cnc_ulong ) {return(false);}
		virtual void Error(int error, int canretry = false, char const * filename=NULL) = 0;

		operator char const * () {return File_Name();};
};

#endif
