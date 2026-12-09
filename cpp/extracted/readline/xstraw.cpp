// Trimmed from XSTRAW.CPP: the `FileStraw` definition only. READLINE.CPP's
// `Read_Line(FileClass &)` adapter constructs a `FileStraw` over the caller's
// file and the stream overload reads through it. `BufferStraw` belongs to
// XSTRAW.CPP's other half and is not reachable from READLINE.CPP.
#include "xstraw.h"
#include <string.h>
#include <stddef.h>

/***********************************************************************************************
 * FileStraw::Get -- Fetch data from the file.                                                 *
 *=============================================================================================*/
int FileStraw::Get(void * source, int slen)
{
	if (Valid_File() && source != NULL && slen > 0) {
		if (!File->Is_Open()) {
			HasOpened = true;
			if (!File->Is_Available()) return(0);
			if (!File->Open(READ)) return(0);
		}

		return(File->Read(source, slen));
	}
	return(0);
}


/***********************************************************************************************
 * FileStraw::~FileStraw -- The destructor for the file straw.                                 *
 *=============================================================================================*/
FileStraw::~FileStraw(void)
{
	if (Valid_File() && HasOpened) {
		File->Close();
		HasOpened = false;
		File = NULL;
	}
}
