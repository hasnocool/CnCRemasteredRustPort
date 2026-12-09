// The sound layer `REDALERT/AUDIO.CPP` reaches, recorded rather than played.
// The module's live arithmetic is which intercept it forwards and which house
// it names; both halves of the differential harness compile this file and
// compare the record.
#include "audiostreamstub.h"

#include <ctype.h>

static CNC_Audio_Record Record;
static unsigned char CNC_Audio_Sample[16];

SpecialClass Special;
GameOptionsClass Options;
int SoundOn = 1;
bool Debug_Quiet = false;
VoxType SpeakQueue = VOX_NONE;
static unsigned char CNC_Speech_Buffer[2][64];
void * SpeechBuffer[2] = { CNC_Speech_Buffer[0], CNC_Speech_Buffer[1] };

extern "C" const CNC_Audio_Record * CNC_Audio_Record_Get(void)
{
	return (&Record);
}

extern "C" void CNC_Audio_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

void _makepath(char * buffer, char const * drive, char const * dir,
	char const * fname, char const * ext)
{
	char * p = buffer;
	if (drive && *drive) {
		while (*drive) *p++ = *drive++;
		*p++ = ':';
	}
	if (dir && *dir) {
		while (*dir) *p++ = *dir++;
		*p++ = '\\';
	}
	if (fname) {
		while (*fname) *p++ = *fname++;
	}
	if (ext) {
		while (*ext) *p++ = *ext++;
	}
	*p = 0;
}

int stricmp(char const *a, char const *b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++;
		b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}

void const * MixFileClass::Retrieve(char const * filename)
{
	Record.RetrieveCalls++;
	if (filename) {
		strncpy(Record.RetrieveName, filename, sizeof(Record.RetrieveName) - 1);
		Record.RetrieveName[sizeof(Record.RetrieveName) - 1] = 0;
	}
	return (CNC_Audio_Sample);
}

void On_Sound_Effect(int sound_index, int variation, COORDINATE coord, int house)
{
	Record.OnSoundCalls++;
	Record.SoundIndex = sound_index;
	Record.Variation = variation;
	Record.Coord = coord;
	Record.SoundHouse = house;
}

void On_Speech(int speech_index, HouseClass * house)
{
	Record.OnSpeechCalls++;
	Record.SpeechIndex = speech_index;
	Record.SpeechHouse = house;
}

void On_Ping(HouseClass const * player_ptr, COORDINATE coord)
{
	Record.OnPingCalls++;
	Record.PingHouse = (void *)player_ptr;
	Record.PingCoord = coord;
}
