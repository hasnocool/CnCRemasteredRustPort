#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Recorder leaves + PCX file/buffer stubs for WINSTUB.CPP. Translated
// with the unit (the rulesstub.cpp precedent).
#include "winstubstub.h"

ThemeClass Theme;
MapStub Map;
MouseClass *WWMouse = NULL;
GraphicViewPortClass VisiblePage;
GraphicViewPortClass HiddenPage;
GraphicViewPortClass SeenBuff;
GraphicViewPortClass HidPage;
PaletteClass CCPalette;
KeyboardStub *Keyboard = NULL;
int SoundOn = 0;
unsigned char GamePaletteBuf[768];
unsigned char *GamePalette = GamePaletteBuf;
HANDLE MainWindow = NULL;

unsigned char PaletteInterpolationTable[256][256];
unsigned char *InterpolatedPalettes[100];
BOOL PalettesRead = 0;
unsigned int PaletteCounter = 0;

int CNC_Winstub_StopSoundCalls = 0;
int CNC_Winstub_StartSoundCalls = 0;
int CNC_Winstub_StartSoundLastArg = 0;
int CNC_Winstub_RestoreIconsCalls = 0;
int CNC_Winstub_IncreaseCalls = 0;
int CNC_Winstub_IncreaseLast[4] = {0, 0, 0, 0};
unsigned char *CNC_Winstub_IncreasePalette = NULL;
int CNC_Winstub_SetPaletteCalls = 0;
unsigned char *CNC_Winstub_SetPaletteLast = NULL;
int CNC_Winstub_MouseStateCalls = 0;
int CNC_Winstub_MouseTrueRemaining = 0;
int CNC_Winstub_ShowMouseCalls = 0;
int CNC_Winstub_PostMessageCalls = 0;
UINT CNC_Winstub_PostLastMsg = 0;
WPARAM CNC_Winstub_PostLastW = 0;
LPARAM CNC_Winstub_PostLastL = 0;
void *CNC_Winstub_PostLastHwnd = NULL;
int CNC_Winstub_ExitCalls = 0;
UINT CNC_Winstub_ExitCode = 0;
int CNC_Winstub_MsgBoxCalls = 0;
char CNC_Winstub_MsgBoxA[128] = "";
char CNC_Winstub_MsgBoxB[128] = "";
int CNC_Winstub_MsgBoxC = 0;
int CNC_Winstub_QuitAfter = 0;
int CNC_Winstub_GlyphCalls = 0;
int CNC_Winstub_InvalidateIconsCalls = 0;
char CNC_Winstub_GlyphText[128] = "";

static char RegNames[8][32];
static unsigned char const *RegData[8];
static int RegLen[8];
static int RegCount = 0;

void CNC_Winstub_ResetRecorders(void) {
	CNC_Winstub_StopSoundCalls = 0;
	CNC_Winstub_StartSoundCalls = 0;
	CNC_Winstub_StartSoundLastArg = 0;
	CNC_Winstub_RestoreIconsCalls = 0;
	CNC_Winstub_IncreaseCalls = 0;
	for (int i = 0; i < 4; i++) CNC_Winstub_IncreaseLast[i] = 0;
	CNC_Winstub_IncreasePalette = NULL;
	CNC_Winstub_SetPaletteCalls = 0;
	CNC_Winstub_SetPaletteLast = NULL;
	CNC_Winstub_MouseStateCalls = 0;
	CNC_Winstub_MouseTrueRemaining = 0;
	CNC_Winstub_ShowMouseCalls = 0;
	CNC_Winstub_PostMessageCalls = 0;
	CNC_Winstub_PostLastMsg = 0;
	CNC_Winstub_PostLastW = 0;
	CNC_Winstub_PostLastL = 0;
	CNC_Winstub_PostLastHwnd = NULL;
	CNC_Winstub_ExitCalls = 0;
	CNC_Winstub_ExitCode = 0;
	CNC_Winstub_MsgBoxCalls = 0;
	CNC_Winstub_MsgBoxA[0] = '\0';
	CNC_Winstub_MsgBoxB[0] = '\0';
	CNC_Winstub_MsgBoxC = 0;
	CNC_Winstub_QuitAfter = 0;
	CNC_Winstub_GlyphCalls = 0;
	CNC_Winstub_InvalidateIconsCalls = 0;
	CNC_Winstub_GlyphText[0] = '\0';
	Theme.SuspendCalls = 0;
	Theme.StopCalls = 0;
	Theme.WhatPlayingCalls = 0;
	Map.FlagCalls = 0;
	Map.LastFlag = false;
	VisiblePage.ClearCalls = 0;
	HiddenPage.ClearCalls = 0;
	VisiblePage.BlitCalls = 0;
	HiddenPage.BlitCalls = 0;
	CCPalette.SetCalls = 0;
}

void CNC_Winstub_RegisterFile(char const *name, unsigned char const *data, int len) {
	if (RegCount >= 8) return;
	strncpy(RegNames[RegCount], name, 31);
	RegNames[RegCount][31] = '\0';
	RegData[RegCount] = data;
	RegLen[RegCount] = len;
	RegCount++;
}

GraphicViewPortClass::GraphicViewPortClass(void)
	: Width(0), Height(0), Buffer(NULL), LockCount(0), ClearCalls(0),
	  BlitCalls(0), LastSrcW(0), LastSrcH(0) {}
void GraphicViewPortClass::Clear(void) { ClearCalls++; }
int GraphicViewPortClass::Get_LockCount(void) { return LockCount; }

GraphicBufferClass::GraphicBufferClass(int width, int height, unsigned char *buffer, cnc_long size)
	: Width(width), Height(height), Buffer(buffer), Size(size), Owned(false) {
	if (!Buffer) {
		Buffer = new unsigned char[size > 0 ? size : 1];
		memset(Buffer, 0, (size_t)(size > 0 ? size : 1));
		Owned = true;
	}
}
GraphicBufferClass::~GraphicBufferClass(void) {
	if (Owned) delete [] Buffer;
}
unsigned char *GraphicBufferClass::Get_Buffer(void) { return Buffer; }
void GraphicBufferClass::Blit(GraphicViewPortClass &dst) {
	dst.BlitCalls++;
	dst.LastSrcW = Width;
	dst.LastSrcH = Height;
	if (Buffer && dst.Buffer && Width > 0 && Height > 0 && dst.Width > 0 && dst.Height > 0) {
		int w = Width < dst.Width ? Width : dst.Width;
		int h = Height < dst.Height ? Height : dst.Height;
		for (int y = 0; y < h; y++) {
			memcpy(dst.Buffer + y * dst.Width, Buffer + y * Width, (size_t)w);
		}
	}
}

CCFileClass::CCFileClass(char const *name) : Data(NULL), Len(0), Pos(0), Available(false), IsOpen(false) {
	Name[0] = '\0';
	if (name) {
		strncpy(Name, name, 31);
		Name[31] = '\0';
	}
	for (int i = 0; i < RegCount; i++) {
		if (strcmp(RegNames[i], Name) == 0) {
			Data = RegData[i];
			Len = RegLen[i];
			Available = true;
			break;
		}
	}
}
bool CCFileClass::Is_Available(void) { return Available; }
int CCFileClass::Open(FileAccessType) {
	IsOpen = Available;
	return IsOpen ? 1 : 0;
}
int CCFileClass::Read(void *buf, int len) {
	if (!Data || len <= 0 || Pos >= Len) return 0;
	int n = Len - Pos < len ? Len - Pos : len;
	memcpy(buf, Data + Pos, (size_t)n);
	Pos += n;
	return n;
}
int CCFileClass::Seek(cnc_long offset, int whence) {
	if (whence == SEEK_END) Pos = Len + (int)offset;
	else if (whence == SEEK_SET) Pos = (int)offset;
	else Pos += (int)offset;
	if (Pos < 0) Pos = 0;
	return Pos;
}
void CCFileClass::Close(void) { IsOpen = false; }

ThemeClass::ThemeClass(void) : SuspendCalls(0), StopCalls(0), WhatPlayingCalls(0), Playing(THEME_NONE) {}
void ThemeClass::Suspend(void) { SuspendCalls++; }
void ThemeClass::Stop(void) { StopCalls++; }
ThemeType ThemeClass::What_Is_Playing(void) { WhatPlayingCalls++; return Playing; }
MapStub::MapStub(void) : FlagCalls(0), LastFlag(false) {}
void MapStub::Flag_To_Redraw(bool flag) { FlagCalls++; LastFlag = flag; }
MouseClass::MouseClass(void) : ClearCalls(0), SetCalls(0) {}
void MouseClass::Clear_Cursor_Clip(void) { ClearCalls++; }
void MouseClass::Set_Cursor_Clip(void) { SetCalls++; }
PaletteClass::PaletteClass(void) : SetCalls(0) {}
void PaletteClass::Set(void) { SetCalls++; }
KeyboardStub::KeyboardStub(void) : CheckCalls(0) {}
void KeyboardStub::Check(void) {
	CheckCalls++;
}
CCMessageBox::CCMessageBox(void) {}
int CCMessageBox::Process(char const *a, char const *b, bool c) {
	CNC_Winstub_MsgBoxCalls++;
	if (a) { strncpy(CNC_Winstub_MsgBoxA, a, 127); CNC_Winstub_MsgBoxA[127] = '\0'; }
	if (b) { strncpy(CNC_Winstub_MsgBoxB, b, 127); CNC_Winstub_MsgBoxB[127] = '\0'; }
	CNC_Winstub_MsgBoxC = c ? 1 : 0;
	return 1;
}
void GlyphX_Debug_Print(char const *text) {
	CNC_Winstub_GlyphCalls++;
	if (text) { strncpy(CNC_Winstub_GlyphText, text, 127); CNC_Winstub_GlyphText[127] = '\0'; }
}
WWMessageBox::WWMessageBox(void) {}
int WWMessageBox::Process(char const *a, char const *b, bool c) {
	CNC_Winstub_MsgBoxCalls++;
	if (a) { strncpy(CNC_Winstub_MsgBoxA, a, 127); CNC_Winstub_MsgBoxA[127] = '\0'; }
	if (b) { strncpy(CNC_Winstub_MsgBoxB, b, 127); CNC_Winstub_MsgBoxB[127] = '\0'; }
	CNC_Winstub_MsgBoxC = c ? 1 : 0;
	return 1;
}

void Stop_Primary_Sound_Buffer(void) { CNC_Winstub_StopSoundCalls++; }
void Start_Primary_Sound_Buffer(int flag) {
	CNC_Winstub_StartSoundCalls++;
	CNC_Winstub_StartSoundLastArg = flag;
}
void Restore_Cached_Icons(void) { CNC_Winstub_RestoreIconsCalls++; }
void Invalidate_Cached_Icons(void) { CNC_Winstub_InvalidateIconsCalls++; }
void Increase_Palette_Luminance(unsigned char *palette, int r, int g, int b, int cap) {
	CNC_Winstub_IncreaseCalls++;
	CNC_Winstub_IncreasePalette = palette;
	CNC_Winstub_IncreaseLast[0] = r;
	CNC_Winstub_IncreaseLast[1] = g;
	CNC_Winstub_IncreaseLast[2] = b;
	CNC_Winstub_IncreaseLast[3] = cap;
}
void Set_Palette(unsigned char *palette) {
	CNC_Winstub_SetPaletteCalls++;
	CNC_Winstub_SetPaletteLast = palette;
}
int Get_Mouse_State(void) {
	CNC_Winstub_MouseStateCalls++;
	if (CNC_Winstub_MouseTrueRemaining > 0) {
		CNC_Winstub_MouseTrueRemaining--;
		return 1;
	}
	return 0;
}
void Show_Mouse(void) { CNC_Winstub_ShowMouseCalls++; }
int PostMessage(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam) {
	CNC_Winstub_PostMessageCalls++;
	CNC_Winstub_PostLastHwnd = hwnd;
	CNC_Winstub_PostLastMsg = msg;
	CNC_Winstub_PostLastW = wparam;
	CNC_Winstub_PostLastL = lparam;
	return 1;
}
void ExitProcess(UINT code) {
	CNC_Winstub_ExitCalls++;
	CNC_Winstub_ExitCode = code;
}
