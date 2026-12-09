// The closure `REDALERT/CCFILE.CPP` needs that carries behaviour: `Buffer`'s
// bodies (verbatim from `REDALERT/BUFF.CPP`, with `long` pinned to 32 bits) and
// the synthetic `MixFileClass::Offset` probe the differential harness drives.
//
// The probe's filename convention is documented in `ccfilestub.h`: names that
// begin ``MIX!`` report a resident member, names that begin ``MIXDISK!`` report
// a member of `ARCHIVE.MIX` on disk, and every other name -- including the
// recursive ``ARCHIVE.MIX`` lookup the date/time routines make -- is not in a
// mixfile. Both halves of the differential harness compile this one definition,
// so what is compared is the module's routing, not an archive reader.
#include "ccfilestub.h"

int RequiredCD = -1;
int RunningAsDLL = 0;

/* ---------------------------------------------------------------- Buffer */

Buffer::Buffer(void * buffer, int32_t size) :
	BufferPtr(buffer),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(char * buffer, int32_t size) :
	BufferPtr(buffer),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(void const * buffer, int32_t size) :
	BufferPtr((void *)buffer),
	Size(size),
	IsAllocated(false)
{
}

Buffer::Buffer(int32_t size) :
	BufferPtr(NULL),
	Size(size),
	IsAllocated(false)
{
	if (size > 0) {
		BufferPtr = new char[size];
		IsAllocated = true;
	}
}

Buffer::Buffer(Buffer const & buffer) :
	IsAllocated(false)
{
	BufferPtr = buffer.BufferPtr;
	Size = buffer.Size;
}

Buffer & Buffer::operator = (Buffer const & buffer)
{
	if (&buffer != this) {
		if (IsAllocated) {
			delete [] BufferPtr;
		}
		IsAllocated = false;
		BufferPtr = buffer.BufferPtr;
		Size = buffer.Size;
	}
	return (*this);
}

Buffer::~Buffer(void)
{
	Reset();
}

void Buffer::Reset(void)
{
	if (IsAllocated) {
		delete [] BufferPtr;
	}
	BufferPtr = NULL;
	Size = 0;
	IsAllocated = false;
}

/* ------------------------------------------------------- the mixfile probe */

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
		if (offset) *offset = 0;
		if (size) *size = 16;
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
