// The closure `TIBERIANDAWN/CCFILE.CPP` needs that carries behaviour: the
// synthetic `MixFileClass::Offset` probe the differential harness drives.
//
// The probe's filename convention is documented in `ccfilestub.h`: names that
// begin ``MIX!`` report a resident member, names that begin ``MIXDISK!`` report
// a member of an archive on disk (the rest of the name is the archive path),
// and every other name -- including the recursive archive lookup the date/time
// routines make -- is not in a mixfile. Both halves of the differential harness
// compile this one definition, so what is compared is the module's routing,
// not an archive reader.
#include "ccfilestub.h"

int RequiredCD = -1;
int RunningAsDLL = 0;

static char CNC_Mix_Payload[16] = {
	'M', 'I', 'X', '-', 'P', 'A', 'Y', 'L',
	'O', 'A', 'D', '-', '0', '1', '2', '3'
};

static MixFileClass CNC_Mix_Archive("ARCHIVE.MIX");

bool MixFileClass::Offset(char const *filename, void ** realptr,
	MixFileClass ** mixfile, cnc_long * offset, cnc_long * size)
{
	if (filename == NULL) return (false);

	if (strncmp(filename, "MIX!", 4) == 0) {
		if (realptr) *realptr = CNC_Mix_Payload;
		if (mixfile) *mixfile = &CNC_Mix_Archive;
		if (offset) *offset = 4;
		if (size) *size = 8;
		return (true);
	}

	if (strncmp(filename, "MIXDISK!", 8) == 0) {
		/* The rest of the requested name is the archive path, so a caller can
		** put the archive anywhere without changing the process directory. */
		CNC_Mix_Archive.Filename = strdup(filename + 8);
		if (realptr) *realptr = NULL;
		if (mixfile) *mixfile = &CNC_Mix_Archive;
		if (offset) *offset = 4;
		if (size) *size = 8;
		return (true);
	}

	return (false);
}

/* The loader the compat shim calls is not in the closure; it reads a file and
** returns its bytes. A null result is the one outcome the shim's signature can
** carry without the loader. */
void * Load_Alloc_Data(CCFileClass &)
{
	return (NULL);
}
