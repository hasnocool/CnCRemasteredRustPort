// The behavioural half of the `bbdata_td` closure.
//
// `Load_Alloc_Data` is the shipped whole-file allocator (`JSHELL.CPP` in the
// Red Alert tree): allocate the reported size and read the file into it. The
// unit only reaches it when `RawFileClass::Is_Available` succeeds; the stub
// reports the shape files absent, so the shipped `MixFileClass::Retrieve`
// branch is the one exercised, but the symbol must still exist.
#include "bbdatastub.h"

void * Load_Alloc_Data(FileClass & file)
{
	int32_t size = file.Size();
	char * ptr = new char [size];
	if (ptr) {
		file.Read(ptr, size);
	}
	return((void *)ptr);
}
