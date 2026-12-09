// The sound layer `TIBERIANDAWN/AUDIO.CPP` reaches, recorded rather than
// played. The module's arithmetic is which extension it chooses and which
// sample handle it asks for; both halves of the differential harness compile
// this file and compare the record.
#include "audiostreamstub.h"

static CNC_Audio_Record Record;
static unsigned char CNC_Audio_Sample[16];

SpecialClass Special;
GameOptionsClass Options;
int SoundOn = 1;
VoxType SpeakQueue = VOX_NONE;
static unsigned char CNC_Speech_Buffer[64];
void * SpeechBuffer = CNC_Speech_Buffer;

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

void const * MixFileClass::Retrieve(char const * filename)
{
	Record.RetrieveCalls++;
	if (filename) {
		strncpy(Record.RetrieveName, filename, sizeof(Record.RetrieveName) - 1);
		Record.RetrieveName[sizeof(Record.RetrieveName) - 1] = 0;
	}
	return (CNC_Audio_Sample);
}

void On_Sound_Effect(int sound_index, int variation, COORDINATE coord)
{
	Record.OnSoundCalls++;
	Record.SoundIndex = sound_index;
	Record.Variation = variation;
	Record.Coord = coord;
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
	(void)player_ptr;
	Record.PingCoord = coord;
}
