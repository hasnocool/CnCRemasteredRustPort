// The recorder TU for the `REDALERT/THEME.CPP` closure.
//
// This is the C++ side of the differential harness. It defines the globals the
// stub header declares and records every closure call the theme engine makes:
// the score-file availability question, the streaming start, callback, stop,
// status and fade, plus the arguments of each. The Rust crate mirrors these
// recorders in `rust/cnc_theme/src/lib.rs`.
#include "theme.h"

#include <string.h>

struct CNC_Theme_Record {
	int FileCalls;
	int FileAvailable;
	char FileName[64];

	int StreamCalls;
	char StreamName[64];
	int StreamVolume;

	int Callbacks;
	int StopCalls;
	int StopHandle;
	int StatusCalls;
	int StatusResult;
	int FadeCalls;
	int FadeHandle;
	int FadeTicks;
};

extern "C" {
struct CNC_Theme_Record CNC_Theme_Rec;
}

GameOptionsClass Options = { 255, 0, 0 };
bool ScoresPresent = true;
int SampleType = 1;
bool Debug_Quiet = false;

HouseClass * PlayerPtr = NULL;
SessionClass Session = { GAME_NORMAL };
ScenarioClass Scen = { 1 };

static void copy_name(char * dest, char const * source)
{
	size_t i = 0;
	if (source != NULL) {
		while (source[i] != '\0' && i < 63) {
			dest[i] = source[i];
			i++;
		}
	}
	dest[i] = '\0';
}

extern "C" bool CNC_File_Available(char const * filename)
{
	CNC_Theme_Rec.FileCalls++;
	copy_name(CNC_Theme_Rec.FileName, filename);
	return CNC_Theme_Rec.FileAvailable != 0;
}

int File_Stream_Sample_Vol(char const * filename, int volume, bool)
{
	CNC_Theme_Rec.StreamCalls++;
	copy_name(CNC_Theme_Rec.StreamName, filename);
	CNC_Theme_Rec.StreamVolume = volume;
	return 1;
}

void Sound_Callback(void)
{
	CNC_Theme_Rec.Callbacks++;
}

void Stop_Sample(int handle)
{
	CNC_Theme_Rec.StopCalls++;
	CNC_Theme_Rec.StopHandle = handle;
}

int Sample_Status(int handle)
{
	(void)handle;
	CNC_Theme_Rec.StatusCalls++;
	return CNC_Theme_Rec.StatusResult;
}

void Fade_Sample(int handle, int ticks)
{
	CNC_Theme_Rec.FadeCalls++;
	CNC_Theme_Rec.FadeHandle = handle;
	CNC_Theme_Rec.FadeTicks = ticks;
}

extern "C" void CNC_Theme_Rec_Reset(void)
{
	memset(&CNC_Theme_Rec, 0, sizeof(CNC_Theme_Rec));
	CNC_Theme_Rec.FileAvailable = 1;
	CNC_Theme_Rec.StatusResult = 1;
}

extern "C" struct CNC_Theme_Record * CNC_Theme_Rec_Get(void)
{
	return &CNC_Theme_Rec;
}
