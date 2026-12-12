#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure STARTUP.CPP reaches: recorders over scripted inputs.
// Translated with the unit (see startupstub.h).
#include "startupstub.h"

StartupStubRecord StubRecord;
cnc_long StubRamFreeValue;
bool StubParseResult;
cnc_long StubDiskFreeValue;
bool StubConfigAvailable;
bool StubAudioResult;
bool StubDDEGameInfo;
int StubVideoResults[8];
int StubVideoResultCount;
int StubVideoResultIndex;
char StubExePath[256];
bool StubMMXResult;
void * StubFindWindowResult;
char StubRawData[8192];
cnc_long StubRawLen;
int StubMessageBoxResult = 1;

NewConfigType NewConfig;
SpecialClass Special;
int IsBridge;
IPXAddressClass BridgeNet;
unsigned char * Palette;
bool MMXAvailable;
bool IsV107;
BOOL CC95AlreadyRunning;
OptionsClass Options;
IPXClass Ipx;
Keyboard Kbd;
WWMouseClass * WWMouse;
WinTimerClass * WindowsTimer;
GraphicBufferClass VisiblePage;
GraphicBufferClass HiddenPage;
GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass ModeXBuff;
DDEServerClass DDEServer;
int ScreenWidth;
int ScreenHeight;
HWND MainWindow;
bool ReadyToQuit = false;
bool RunningAsDLL;
bool SoundOn;
int MouseInstalled;
bool BreakoutAllowed;
bool SlowPalette;
bool AllowHardwareBlitFills;
int WindowList[9][2];
void (*Memory_Error)(void);
void (*Memory_Error_Exit)(char * string);




void Stub_SetVideoResults(int const * results, int count)
{
	int i;
	StubVideoResultCount = count < 8 ? count : 8;
	StubVideoResultIndex = 0;
	for (i = 0; i < StubVideoResultCount; i++) {
		StubVideoResults[i] = results[i];
	}
}

static void stub_copy(char * dst, char const * src, unsigned size)
{
	unsigned i;
	if (!dst || !size) {
		return;
	}
	if (!src) {
		src = "";
	}
	for (i = 0; i + 1 < size && src[i]; i++) {
		dst[i] = src[i];
	}
	dst[i] = 0;
}

void Stub_Reset(void)
{
	memset(&StubRecord, 0, sizeof(StubRecord));
	StubRamFreeValue = 20000000;
	StubParseResult = true;
	StubDiskFreeValue = 20000000;
	StubConfigAvailable = true;
	StubAudioResult = true;
	StubDDEGameInfo = false;
	StubVideoResultCount = 0;
	StubVideoResultIndex = 0;
	strcpy(StubExePath, "C:\\CONQUER.EXE");
	StubMMXResult = false;
	StubFindWindowResult = NULL;
	StubRawData[0] = '\0';
	StubRawLen = 0;
	StubMessageBoxResult = 1;
	MMXAvailable = false;
	IsV107 = false;
	IsBridge = 0;
}

void Memory_Error_Handler(void)
{
	StubRecord.GlyphXPrintCalls++;
}

IPXAddressClass::IPXAddressClass(void)
{
	memset(NetworkNumber, 0, sizeof(NetworkNumber));
	memset(NodeAddress, 0, sizeof(NodeAddress));
}

IPXAddressClass::IPXAddressClass(NetNumType net, NetNodeType node)
{
	memcpy(NetworkNumber, net, sizeof(NetworkNumber));
	memcpy(NodeAddress, node, sizeof(NodeAddress));
}

FileClass::FileClass(void)
{
	FileName[0] = 0;
}

RawFileClass::RawFileClass(void)
{
	Available = StubConfigAvailable ? 1 : 0;
}

RawFileClass::RawFileClass(char const * filename)
{
	stub_copy(FileName, filename, sizeof(FileName));
	Available = StubConfigAvailable ? 1 : 0;
}

bool RawFileClass::Is_Available(void)
{
	return Available != 0;
}

cnc_long RawFileClass::Size(void)
{
	StubRecord.RawSizeCalls++;
	return StubRawLen + 1;
}

cnc_long RawFileClass::Read(void * buffer, cnc_long size)
{
	StubRecord.RawReadCalls++;
	StubRecord.RawReadLastLen = (int)size;
	cnc_long n = size < StubRawLen ? size : StubRawLen;
	if (buffer && size > 0) {
		memset(buffer, 0, (size_t)size);
	}
	if (buffer && n > 0) {
		memcpy(buffer, StubRawData, (size_t)n);
	}
	return n;
}

cnc_long RawFileClass::Write(void const * buffer, cnc_long size)
{
	StubRecord.RawWriteCalls++;
	StubRecord.RawWriteLastLen = (int)size;
	cnc_long n = size < 511 ? size : 511;
	if (buffer && n > 0) {
		memcpy(StubRecord.RawWriteLastText, buffer, (size_t)n);
	}
	StubRecord.RawWriteLastText[n] = '\0';
	return size;
}


int Keyboard::Get(void)
{
	StubRecord.KeyboardGets++;
	return 0;
}

int Keyboard::Check(void)
{
	StubRecord.KeyboardCheckCalls++;
	if (StubRecord.QuitAfter > 0 && StubRecord.KeyboardCheckCalls >= StubRecord.QuitAfter) {
		ReadyToQuit = 2;
	}
	return 0;
}

void Keyboard::Clear(void)
{
	StubRecord.KeyboardClearCalls++;
}

WinTimerClass::WinTimerClass(void)
{
	Freq = 0;
	Partial = 0;
}

WinTimerClass::WinTimerClass(int freq, int partial)
{
	StubRecord.TimerNews++;
	Freq = freq;
	Partial = partial;
}

int WinTimerClass::Get_System_Tick_Count(void)
{
	return 0;
}

GraphicBufferClass::GraphicBufferClass(void)
{
	Width = 0;
	Height = 0;
	Flags = 0;
	InitCalls = 0;
	AttachCalls = 0;
	ClearCalls = 0;
	BlitCalls = 0;
}

void GraphicBufferClass::Init(int w, int h, void * buffer, int size, GBC_Enum flags)
{
	(void)buffer;
	(void)size;
	Width = w;
	Height = h;
	Flags = (int)flags;
	InitCalls++;
}

void GraphicBufferClass::Clear(void)
{
	ClearCalls++;
	StubRecord.ClearCalls++;
}

int GraphicBufferClass::Get_Width(void)
{
	return Width;
}

int GraphicBufferClass::Get_Height(void)
{
	return Height;
}

void GraphicBufferClass::Attach(GraphicBufferClass * page, int x, int y, int w, int h)
{
	(void)page;
	(void)x;
	(void)y;
	Width = w;
	Height = h;
	AttachCalls++;
	StubRecord.SeenAttachCalls++;
}

void GraphicBufferClass::Attach_DD_Surface(GraphicBufferClass * page)
{
	(void)page;
	AttachCalls++;
}

void GraphicBufferClass::Blit(GraphicBufferClass & source)
{
	(void)source;
	BlitCalls++;
}

WWMouseClass::WWMouseClass(void)
{
	X = 0;
	Y = 0;
}

WWMouseClass::WWMouseClass(GraphicBufferClass * page, int x, int y)
{
	(void)page;
	StubRecord.MouseNews++;
	X = x;
	Y = y;
}


IPXClass::IPXClass(void)
{
	Active = 0;
	Socket = 0;
	SetSocketCalls = 0;
}

int IPXClass::Is_IPX(void)
{
	return Active;
}

void IPXClass::Set_Socket(int socket)
{
	Socket = socket;
	SetSocketCalls++;
	StubRecord.SetSocketCalls++;
}

DDEServerClass::DDEServerClass(void)
{
}

bool DDEServerClass::Get_MPlayer_Game_Info(void)
{
	return StubDDEGameInfo;
}

void MixFileClass::Free_All(void)
{
	StubRecord.MixFreeAllCalls++;
}

SpecialClass::SpecialClass(void)
{
	IsFromInstall = 0;
	IsFromWChat = 0;
}

OptionsClass::OptionsClass(void)
{
	GameSpeed = 0;
	AdjustCalls = 0;
}

void OptionsClass::Adjust_Variables_For_Resolution(void)
{
	AdjustCalls++;
	StubRecord.OptionsAdjustCalls++;
}

cnc_long Ram_Free(int type)
{
	(void)type;
	StubRecord.RamFreeCalls++;
	return StubRamFreeValue;
}

bool Parse_Command_Line(int argc, char ** argv)
{
	(void)argc;
	(void)argv;
	StubRecord.ParseCalls++;
	return StubParseResult;
}

cnc_long Disk_Space_Available(void)
{
	StubRecord.DiskCalls++;
	return StubDiskFreeValue;
}

void Create_Main_Window(HINSTANCE instance, int command_show, int width, int height)
{
	(void)instance;
	(void)command_show;
	StubRecord.CreateWindowCalls++;
	StubRecord.LastCreateWidth = width;
	StubRecord.LastCreateHeight = height;
}

bool Audio_Init(HWND window, int bits, bool stereo, int rate, int param)
{
	(void)window;
	(void)bits;
	(void)stereo;
	(void)rate;
	(void)param;
	StubRecord.AudioInitCalls++;
	return StubAudioResult;
}

bool Set_Video_Mode(HWND window, int width, int height, int bits)
{
	(void)window;
	(void)bits;
	StubRecord.VideoModeCalls++;
	StubRecord.LastVideoWidth = width;
	StubRecord.LastVideoHeight = height;
	if (StubVideoResultIndex < StubVideoResultCount) {
		int result = StubVideoResults[StubVideoResultIndex];
		StubVideoResultIndex++;
		return result != 0;
	}
	return true;
}

void Check_Use_Compressed_Shapes(void)
{
	StubRecord.CompressedShapesCalls++;
}

bool Read_Private_Config_Struct(char * profile, NewConfigType * config)
{
	(void)profile;
	(void)config;
	StubRecord.ConfigStructCalls++;
	return true;
}

void CCDebugString(char const * text)
{
	(void)text;
}

void Main_Game(int argc, char ** argv)
{
	StubRecord.MainGameCalls++;
	StubRecord.MainGameArgc = argc;
	if (argc > 0 && argv && argv[0]) {
		stub_copy(StubRecord.MainGameArgv0, argv[0], sizeof(StubRecord.MainGameArgv0));
	}
}

void Check_From_WChat(char * file)
{
	(void)file;
	StubRecord.CheckWChatCalls++;
}

void GlyphX_Debug_Print(char const * text)
{
	StubRecord.GlyphXPrintCalls++;
	stub_copy(StubRecord.LastGlyphX, text, sizeof(StubRecord.LastGlyphX));
}

void Sound_End(void)
{
	StubRecord.SoundEndCalls++;
}

void Free_Heaps(void)
{
	StubRecord.FreeHeapsCalls++;
}

void DLL_Shutdown(void)
{
	StubRecord.DLLShutdownCalls++;
}

void Free(void * ptr)
{
	free(ptr);
}

int MessageBox(HWND window, char const * text, char const * caption, unsigned type)
{
	(void)window;
	(void)text;
	(void)caption;
	StubRecord.MessageBoxCalls++;
	StubRecord.LastMessageBoxType = (int)type;
	return StubMessageBoxResult;
}

int PostMessage(HWND window, unsigned message, WPARAM wparam, LPARAM lparam)
{
	(void)window;
	(void)wparam;
	(void)lparam;
	StubRecord.PostMessageCalls++;
	StubRecord.LastPostMessage = (int)message;
	return 1;
}

unsigned GetModuleFileName(HINSTANCE instance, char * buffer, unsigned size)
{
	(void)instance;
	StubRecord.GetModuleFileNameCalls++;
	stub_copy(StubRecord.ExePathCopy, StubExePath, sizeof(StubRecord.ExePathCopy));
	if (buffer && size) {
		stub_copy(buffer, StubExePath, size);
	}
	return size ? (unsigned)strlen(buffer) : 0;
}

int getch(void)
{
	return 0;
}

GameType GameToPlay = GAME_NORMAL;

void * Alloc(unsigned size, MemType type)
{
	void *ptr = malloc(size ? size : 1);
	if (ptr && type == MEM_CLEAR) {
		memset(ptr, 0, size);
	}
	return ptr;
}

void * operator new[](size_t size, MemType type)
{
	void *ptr = malloc(size ? size : 1);
	if (ptr && type == MEM_CLEAR) {
		memset(ptr, 0, size);
	}
	return ptr;
}

char * Text_String(int id)
{
	static char buffer[64];
	sprintf(buffer, "#%d", id);
	return buffer;
}

extern "C" int stricmp(char const * a, char const * b)
{
	if (!a) {
		a = "";
	}
	if (!b) {
		b = "";
	}
	while (*a && *b) {
		int ca = (unsigned char)*a;
		int cb = (unsigned char)*b;
		if (ca >= 'A' && ca <= 'Z') {
			ca += 32;
		}
		if (cb >= 'A' && cb <= 'Z') {
			cb += 32;
		}
		if (ca != cb) {
			return ca - cb;
		}
		a++;
		b++;
	}
	return (unsigned char)*a - (unsigned char)*b;
}

void * operator new(size_t size, MemType type)
{
	void *ptr = malloc(size ? size : 1);
	if (ptr && type == MEM_CLEAR) {
		memset(ptr, 0, size);
	}
	return ptr;
}

void Uninit_Game(void)
{
	StubRecord.UninitGameCalls++;
}

int Get_Key(void)
{
	StubRecord.GetKeyCalls++;
	return 0;
}

HWND FindWindow(char const * class_name, char const * window_name)
{
	StubRecord.FindWindowCalls++;
	stub_copy(StubRecord.LastFindWindowClass, class_name, sizeof(StubRecord.LastFindWindowClass));
	stub_copy(StubRecord.LastFindWindowName, window_name, sizeof(StubRecord.LastFindWindowName));
	return (HWND)StubFindWindowResult;
}

int SetForegroundWindow(HWND)
{
	StubRecord.SetForegroundCalls++;
	return 1;
}

int ShowWindow(HWND, int)
{
	StubRecord.ShowWindowCalls++;
	return 1;
}

extern "C" bool Detect_MMX_Availability(void)
{
	StubRecord.MMXDetectCalls++;
	return StubMMXResult;
}

extern "C" void Init_MMX(void)
{
	StubRecord.InitMMXCalls++;
}

void * Load_Alloc_Data(RawFileClass &)
{
	StubRecord.LoadAllocCalls++;
	void *ptr = malloc((size_t)(StubRawLen > 0 ? StubRawLen : 1));
	if (ptr && StubRawLen > 0) {
		memcpy(ptr, StubRawData, (size_t)StubRawLen);
	}
	return ptr;
}

void Stub_SetRawContent(char const * text)
{
	stub_copy(StubRawData, text, sizeof(StubRawData));
	StubRawLen = (cnc_long)strlen(StubRawData);
}

/* Miniature INI profile scan over a flat text buffer (same algorithm
** as the terrain stub): case-insensitive section/entry matching. */
static bool Profile_FindSection(char const *profile, char const *section,
	char const **body_start, char const **body_end)
{
	char const *p = profile;
	bool in_section = false;
	*body_start = NULL;
	*body_end = NULL;
	while (*p) {
		char const *line = p;
		char const *nl = strchr(p, '\n');
		char const *line_end = nl ? nl : p + strlen(p);
		char const *next = nl ? nl + 1 : line_end;
		char const *e = line_end;
		while (e > line && (e[-1] == '\r' || e[-1] == ' ' || e[-1] == '\t')) e--;
		char const *s = line;
		while (s < e && (*s == ' ' || *s == '\t')) s++;
		if (s < e && *s == '[') {
			char const *close = s + 1;
			while (close < e && *close != ']') close++;
			if (in_section) {
				*body_end = line;
				return true;
			}
			if (close < e && (size_t)(close - (s + 1)) == strlen(section) &&
				strncasecmp(s + 1, section, strlen(section)) == 0) {
				in_section = true;
				*body_start = next;
			}
		}
		p = next;
		if (!nl) break;
	}
	if (in_section) {
		*body_end = profile + strlen(profile);
		return true;
	}
	return false;
}

static void Profile_Copy(char *ret, int retlen, char const *src, size_t len)
{
	if (!ret || retlen <= 0) return;
	size_t n = len < (size_t)(retlen - 1) ? len : (size_t)(retlen - 1);
	memcpy(ret, src, n);
	ret[n] = '\0';
}

char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char *profile)
{
	char const *body = NULL;
	char const *body_end = NULL;
	StubRecord.ProfileGetCalls++;
	if (!profile || !section) { Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0); return retbuffer; }
	if (!Profile_FindSection(profile, section, &body, &body_end)) {
		Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0);
		return retbuffer;
	}
	if (!entry) {
		int out = 0;
		char const *p = body;
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq && eq > p) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t' || ke[-1] == '\r')) ke--;
				if (ke > p && out < retlen - 1) {
					size_t klen = (size_t)(ke - p);
					size_t room = (size_t)(retlen - 1 - out);
					if (klen > room) klen = room;
					memcpy(retbuffer + out, p, klen);
					out += (int)klen;
					if (out < retlen) retbuffer[out++] = '\0';
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
		if (retbuffer && retlen > 0) retbuffer[out < retlen ? out : retlen - 1] = '\0';
		return retbuffer;
	}
	{
		char const *p = body;
		size_t elen = strlen(entry);
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				if ((size_t)(ke - p) == elen && strncasecmp(p, entry, elen) == 0) {
					char const *vs = eq + 1;
					while (vs < line_end && (*vs == ' ' || *vs == '\t')) vs++;
					char const *ve = line_end;
					while (ve > vs && (ve[-1] == '\r' || ve[-1] == ' ' || ve[-1] == '\t')) ve--;
					Profile_Copy(retbuffer, retlen, vs, (size_t)(ve - vs));
					return retbuffer;
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
	}
	Profile_Copy(retbuffer, retlen, def ? def : "", def ? strlen(def) : 0);
	return retbuffer;
}

int WWGetPrivateProfileInt(char const *section, char const *entry, int def, char *profile)
{
	char buf[64];
	StubRecord.ProfileIntCalls++;
	WWGetPrivateProfileString(section, entry, NULL, buf, sizeof(buf), profile);
	/* WWGetPrivateProfileString already counted as a Get; the Int
	** wrapper counts separately above via ProfileIntCalls. */
	if (!buf[0]) return def;
	return atoi(buf);
}

bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile)
{
	char const *body = NULL;
	char const *body_end = NULL;
	StubRecord.ProfileWriteCalls++;
	if (!profile || !section) return false;
	if (!Profile_FindSection(profile, section, &body, &body_end)) {
		size_t len = strlen(profile);
		if (entry && string) {
			sprintf(profile + len, "[%s]\n%s=%s\n", section, entry, string);
		} else if (entry) {
			sprintf(profile + len, "[%s]\n", section);
		}
		return true;
	}
	if (!entry) return true;
	{
		char const *p = body;
		size_t elen = strlen(entry);
		while (p < body_end) {
			char const *nl = strchr(p, '\n');
			char const *line_end = nl && nl < body_end ? nl : body_end;
			char const *after = nl && nl < body_end ? nl + 1 : body_end;
			char const *eq = NULL;
			for (char const *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq) {
				char const *ke = eq;
				while (ke > p && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				if ((size_t)(ke - p) == elen && strncasecmp(p, entry, elen) == 0) {
					if (!string) {
						if ((char *)p != after) {
							memmove((char *)p, after, strlen(after) + 1);
						}
					} else {
						char tmp[512];
						snprintf(tmp, sizeof(tmp), "%s=%s\n", entry, string);
						if ((char *)p + strlen(tmp) != after) {
							memmove((char *)p + strlen(tmp), after, strlen(after) + 1);
						}
						memcpy((char *)p, tmp, strlen(tmp));
					}
					return true;
				}
			}
			if (!nl || nl >= body_end) break;
			p = nl + 1;
		}
	}
	if (string) {
		char tmp[512];
		snprintf(tmp, sizeof(tmp), "%s=%s\n", entry, string);
		if ((char *)body_end + strlen(tmp) != body_end) {
			memmove((char *)body_end + strlen(tmp), body_end, strlen(body_end) + 1);
		}
		memcpy((char *)body_end, tmp, strlen(tmp));
	}
	return true;
}
