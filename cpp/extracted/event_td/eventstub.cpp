// The state and recorders the `event_td` closure keeps out of the
// translation.
//
// `TIBERIANDAWN/EVENT.CPP` reaches the house heap, the play-as house, the
// frame clock, the special options, the message list, the map, the theme
// control, the voice family and the multiplayer timing globals through
// `function.h`/`EXTERNS.H`. They are defined here so the shipped
// `event.cpp` translation unit and the differential harness share one
// instance in the C++ build; the Rust side carries the equivalent state
// in `rust/cnc_event_td/src/lib.rs`.
#include "event.h"

int Frame = 0;
HouseClass *PlayerPtr = 0;
bool GameActive = false;
SpecialClass Special;
SpecialDialogType SpecialDialog = SDLG_NONE;

int CNC_Event_TimeCalls = 0;
int CNC_Event_DebugCalls = 0;
char CNC_Event_DebugLast[256] = "";
int CNC_Event_TextStringLast = 0;
int CNC_Event_SpeakCalls = 0;
int CNC_Event_LastVox = 0;
int CNC_Event_StopCalls = 0;
int CNC_Event_CallBackCalls = 0;

HouseHeap Houses;
MessageList Messages;
int MPlayerTColors[6] = {0, 0, 0, 0, 0, 0};
MapClass Map;
ThemeControl Theme;
DDEServerClass DDEServer;
OptionsClass Options;

unsigned int MPlayerMaxAhead = 0;
int NewMaxAheadFrame1 = 0;
int NewMaxAheadFrame2 = 0;
int DesiredFrameRate = 0;
int MPlayerCount = 0;
unsigned char MPlayerID[6] = {0, 0, 0, 0, 0, 0};
int TheirProcessTime[5] = {0, 0, 0, 0, 0};

TechnoClass *CNC_Event_Technos[64] = {0};
BuildingClass *CNC_Event_Buildings[64] = {0};
ObjectClass *CNC_Event_Objects[64] = {0};

int AnimClass::Created = 0;
int AnimClass::LastType = 0;
unsigned int AnimClass::LastCoord = 0;
int AnimClass::LastOwner = 0;
unsigned int AnimClass::LastVisible = 0;
unsigned long long AnimClass::LastKillTime = 0;
int AnimClass::KillCalls = 0;

int GetSystemTimeAsFileTime(FILETIME *ft)
{
	CNC_Event_TimeCalls++;
	if (ft) {
		ft->dwLowDateTime = 1000000;
		ft->dwHighDateTime = 3;
	}
	return(1);
}

void CCDebugString(char *string)
{
	CNC_Event_DebugCalls++;
	if (string) {
		strncpy(CNC_Event_DebugLast, string, sizeof(CNC_Event_DebugLast) - 1);
		CNC_Event_DebugLast[sizeof(CNC_Event_DebugLast) - 1] = '\0';
	}
}

char const * Text_String(int string)
{
	CNC_Event_TextStringLast = string;
	return("%s changed game options!");
}

void Speak(VoxType voice, HouseClass *house, COORDINATE coord)
{
	(void)house;
	(void)coord;
	CNC_Event_SpeakCalls++;
	CNC_Event_LastVox = (int)voice;
}

void Stop_Speaking(void)
{
	CNC_Event_StopCalls++;
}

bool Is_Speaking(void)
{
	return(false);
}

void Call_Back(void)
{
	CNC_Event_CallBackCalls++;
}
