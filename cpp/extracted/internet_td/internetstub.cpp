#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "internetstub.h"
#include <cstdio>

SessionClass Session;
SpecialClass Special;
GameOptionsClass Options;
int BuildLevel = 0;
int Seed = 0;
int UnitBuildPenalty = 0;
int RequiredCD = 0;
bool RunningAsDLL = false;
DDEServerClass DDEServer;

static CNC_INTERNET_Record record;
static MultiMission scenario_storage[8];

static void copy_bounded(char *dst, char const *src, int cap)
{
	int i = 0;
	if (!dst || cap <= 0) {
		return;
	}
	if (src) {
		while (src[i] && i + 1 < cap) {
			dst[i] = src[i];
			i++;
		}
	}
	dst[i] = 0;
}

void SessionClass::Read_Scenario_Descriptions(void)
{
	record.ReadScenarioDescriptionsCalls++;
}

RawFileClass::RawFileClass(void)
{
	record.RawCtorCalls++;
	FileName[0] = 0;
}

RawFileClass::RawFileClass(char const *filename)
{
	record.RawCtorCalls++;
	copy_bounded(FileName, filename, (int)sizeof(FileName));
	copy_bounded(record.RawName, filename, (int)sizeof(record.RawName));
}

char const *RawFileClass::Set_Name(char const *filename)
{
	record.RawSetNameCalls++;
	copy_bounded(FileName, filename, (int)sizeof(FileName));
	copy_bounded(record.RawName, filename, (int)sizeof(record.RawName));
	return (FileName);
}

int RawFileClass::Is_Available(int forced)
{
	(void)forced;
	record.RawIsAvailableCalls++;
	return (record.RawAvailable);
}

cnc_long RawFileClass::Read(void *buffer, cnc_long size)
{
	cnc_long n = size;
	record.RawReadCalls++;
	if (n > record.RawFillLen) {
		n = record.RawFillLen;
	}
	if (buffer && n > 0) {
		memcpy(buffer, record.RawFill, n);
	}
	return (n);
}

cnc_long RawFileClass::Size(void)
{
	record.RawSizeCalls++;
	return (record.RawSizeVal);
}

CCFileClass::CCFileClass(char const *filename)
{
	record.CCFileCtorCalls++;
	copy_bounded(FileName, filename, (int)sizeof(FileName));
	copy_bounded(record.CCFileName, filename, (int)sizeof(record.CCFileName));
}

CCFileClass::CCFileClass(void)
{
	record.CCFileCtorCalls++;
	FileName[0] = 0;
	record.CCFileName[0] = 0;
}

int CCFileClass::Is_Available(int forced)
{
	(void)forced;
	record.CCFileIsAvailableCalls++;
	return (record.CCFileAvailable);
}

cnc_long CCFileClass::Read(void *buffer, cnc_long size)
{
	cnc_long n = size;
	record.CCFileReadCalls++;
	if (n > record.CCFileFillLen) {
		n = record.CCFileFillLen;
	}
	if (buffer && n > 0) {
		memcpy(buffer, record.CCFileFill, n);
	}
	return (n);
}

void CCFileClass::Close(void)
{
	record.CCFileCloseCalls++;
}

int CCFileClass::Get_CD_Drive(void)
{
	record.GetCDDriveCalls++;
	return (record.CDDrive);
}

char *DDEServerClass::Get_MPlayer_Game_Info(void)
{
	record.DDEGetInfoCalls++;
	return (MPlayerGameInfo);
}

static char const *skip_spaces(char const *p)
{
	while (*p == ' ' || *p == '\t') {
		p++;
	}
	return (p);
}

static int name_equals(char const *begin, int len, char const *name)
{
	int i = 0;
	if (!name) {
		return (0);
	}
	while (i < len && name[i]) {
		if (begin[i] != name[i]) {
			return (0);
		}
		i++;
	}
	return (i == len && name[i] == 0);
}

char *WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char const *profile)
{
	char const *p = profile;
	int in_section = 0;
	record.ProfileStringCalls++;
	copy_bounded(record.LastSection, section, (int)sizeof(record.LastSection));
	copy_bounded(record.LastEntry, entry, (int)sizeof(record.LastEntry));
	if (profile) {
		while (*p) {
			char const *line = skip_spaces(p);
			char const *eol = p;
			while (*eol && *eol != '\n') {
				eol++;
			}
			if (line < eol && *line == '[') {
				char const *close = line + 1;
				while (close < eol && *close != ']') {
					close++;
				}
				in_section = name_equals(line + 1, (int)(close - (line + 1)), section);
			} else if (in_section && line < eol) {
				char const *eq = line;
				while (eq < eol && *eq != '=') {
					eq++;
				}
				if (eq < eol) {
					char const *name_end = eq;
					while (name_end > line && (name_end[-1] == ' ' || name_end[-1] == '\t')) {
						name_end--;
					}
					if (name_equals(line, (int)(name_end - line), entry)) {
						char const *value = skip_spaces(eq + 1);
						char const *value_end = value;
						while (value_end < eol && *value_end != '\r') {
							value_end++;
						}
						while (value_end > value && (value_end[-1] == ' ' || value_end[-1] == '\t')) {
							value_end--;
						}
						int out_len = (int)(value_end - value);
						int cap = retlen - 1;
						if (out_len > cap) {
							out_len = cap;
						}
						if (out_len < 0) {
							out_len = 0;
						}
						memcpy(retbuffer, value, out_len);
						retbuffer[out_len] = 0;
						return (retbuffer);
					}
				}
			}
			p = (*eol == '\n') ? eol + 1 : eol;
		}
	}
	copy_bounded(retbuffer, def, retlen);
	return (retbuffer);
}

int WWGetPrivateProfileInt(char const *section, char const *entry, int def, char const *profile)
{
	char buffer[256];
	record.ProfileIntCalls++;
	if (!profile) {
		return (def);
	}
	WWGetPrivateProfileString(section, entry, "", buffer, (int)sizeof(buffer), profile);
	if (buffer[0] == 0) {
		return (def);
	}
	return (atoi(buffer));
}

HWND FindWindow(char const *class_name, char const *window_name)
{
	(void)class_name;
	(void)window_name;
	record.FindWindowCalls++;
	return ((HWND)record.FindWindowResult);
}

int Get_CD_Index(int cd_drive, int timeout)
{
	record.GetCDIndexCalls++;
	record.GetCDIndexLastDrive = cd_drive;
	record.GetCDIndexLastTimeout = timeout;
	return (record.GetCDIndexResult);
}

bool Expansion_CS_Present(void)
{
	record.ExpansionCSCalls++;
	return (record.ExpansionCS != 0);
}

bool Force_CD_Available(int cd)
{
	record.ForceCDCalls++;
	record.ForceCDLastArg = cd;
	return (record.ForceCDResult != 0);
}

void Emergency_Exit(int code)
{
	record.EmergencyExitCalls++;
	record.EmergencyExitLastCode = code;
}

extern "C" {

CNC_INTERNET_Record *CNC_INTERNET_Record_Get(void)
{
	return (&record);
}

void CNC_INTERNET_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(&Session, 0, sizeof(Session));
	memset(&Special, 0, sizeof(Special));
	memset(&Options, 0, sizeof(Options));
	BuildLevel = 0;
	Seed = 0;
	UnitBuildPenalty = 0;
	RequiredCD = 0;
	RunningAsDLL = false;
	DDEServer.MPlayerGameInfo = 0;
	DDEServer.MPlayerGameInfoLength = 0;
	for (int i = 0; i < 8; i++) {
		scenario_storage[i].ScenarioDescription[0] = 0;
		Session.Scenarios.Items[i] = &scenario_storage[i];
	}
	Session.Scenarios.ItemCount = 0;
	AllSurfaces.SurfacesRestored = 0;
	LogicPage = 0;
	Palette = 0;
	GameStatisticsPacketSent = false;
	SpawnedFromWChat = false;
	memset(MPlayerName, 0, sizeof(MPlayerName));
	memset(MPlayerGameName, 0, sizeof(MPlayerGameName));
	MPlayerColorIdx = 0;
	MPlayerPrefColor = 0;
	MPlayerHouse = HOUSE_NONE;
	MPlayerLocalID = 0;
	MPlayerBases = 0;
	MPlayerCredits = 0;
	MPlayerTiberium = 0;
	MPlayerGoodies = 0;
	MPlayerGhosts = 0;
	MPlayerUnitCount = 0;
	MPlayerMaxAhead = 0;
	FrameSendRate = 0;
	ScenarioIdx = 0;
	Scenario = 0;
}

void CNC_INTERNET_Raw_Set(int available, int size_val, unsigned char const *fill, int fill_len)
{
	record.RawAvailable = available;
	record.RawSizeVal = size_val;
	record.RawFillLen = 0;
	if (fill && fill_len > 0) {
		int n = fill_len;
		if (n > 256) {
			n = 256;
		}
		memcpy(record.RawFill, fill, n);
		record.RawFillLen = n;
	}
}

void CNC_INTERNET_CCFile_Set(int available, unsigned char const *fill, int fill_len)
{
	record.CCFileAvailable = available;
	record.CCFileFillLen = 0;
	if (fill && fill_len > 0) {
		int n = fill_len;
		if (n > 512) {
			n = 512;
		}
		memcpy(record.CCFileFill, fill, n);
		record.CCFileFillLen = n;
	}
}

void CNC_INTERNET_DDE_Info_Set(char const *text)
{
	if (!text) {
		DDEServer.MPlayerGameInfo = 0;
		DDEServer.MPlayerGameInfoLength = 0;
		record.DDEInfoSet = 0;
		record.DDEInfoLen = 0;
		record.DDEInfo[0] = 0;
		return;
	}
	copy_bounded(record.DDEInfo, text, (int)sizeof(record.DDEInfo));
	record.DDEInfoSet = 1;
	record.DDEInfoLen = (int)strlen(record.DDEInfo);
	DDEServer.MPlayerGameInfo = record.DDEInfo;
	DDEServer.MPlayerGameInfoLength = record.DDEInfoLen;
}

void CNC_INTERNET_FindWindow_Set(void *result)
{
	record.FindWindowResult = result;
}

void CNC_INTERNET_ExpansionCS_Set(int present)
{
	record.ExpansionCS = present;
}

void CNC_INTERNET_CDDrive_Set(int drive)
{
	record.CDDrive = drive;
}

void CNC_INTERNET_GetCDIndex_Set(int result)
{
	record.GetCDIndexResult = result;
}

void CNC_INTERNET_ForceCD_Set(int result)
{
	record.ForceCDResult = result;
}

void CNC_INTERNET_Scenario_Set(int index, char const *desc)
{
	if (index < 0 || index >= 8) {
		return;
	}
	copy_bounded(record.ScenarioDescs[index], desc, (int)sizeof(record.ScenarioDescs[index]));
	copy_bounded(scenario_storage[index].ScenarioDescription, desc, (int)sizeof(scenario_storage[index].ScenarioDescription));
	Session.Scenarios.Items[index] = &scenario_storage[index];
}

void CNC_INTERNET_Scenario_Count_Set(int count)
{
	record.ScenarioCount = count;
	Session.Scenarios.ItemCount = count;
}

} // extern "C"


/* ---- TD-only recorders (mirrored in lib.rs) ---- */
GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
GraphicBufferClass * LogicPage = 0;
unsigned char * Palette = 0;
AllSurfacesClass AllSurfaces;
char MPlayerName[MPLAYER_NAME_MAX];
char MPlayerGameName[MPLAYER_NAME_MAX];
int MPlayerColorIdx;
int MPlayerPrefColor;
HousesType MPlayerHouse;
unsigned char MPlayerLocalID;
int MPlayerBases;
int MPlayerCredits;
int MPlayerTiberium;
int MPlayerGoodies;
int MPlayerGhosts;
int MPlayerUnitCount;
cnc_ulong MPlayerMaxAhead;
cnc_ulong FrameSendRate;
int ScenarioIdx;
unsigned Scenario;
bool GameStatisticsPacketSent = false;
bool SpawnedFromWChat = false;

int GraphicBufferClass::Get_Width(void) const { return record.SeenWidth; }
int GraphicBufferClass::Get_Height(void) const { return record.SeenHeight; }
void GraphicBufferClass::Clear(void) { record.ClearCalls++; }

TextButtonClass::TextButtonClass(int id, int text, int flags, int x, int y, int w, int h)
	: Id(id), TextId(text), Flags(flags), X(x), Y(y), W(w), H(h)
{
	record.TextButtonCtorCalls++;
}
void TextButtonClass::Draw_Me(bool redraw)
{
	(void)redraw;
	record.TextButtonDrawCalls++;
}
KeyNumType TextButtonClass::Input(void)
{
	record.TextButtonInputCalls++;
	return (KeyNumType)record.ButtonInput;
}

int CCMessageBox::Process(int text, int ok)
{
	(void)ok;
	record.MessageBoxCalls++;
	record.MessageBoxLastText = text;
	return record.MessageBoxResult1;
}
int CCMessageBox::Process(int text, int button1, int button2)
{
	(void)button1;
	(void)button2;
	record.MessageBoxCalls++;
	record.MessageBoxLastText = text;
	return record.MessageBoxResult2;
}

int Keyboard::Check(void)
{
	record.KeyboardCheckCalls++;
	return record.KeyboardCheckResult;
}

void Fancy_Text_Print(int text, int x, int y, int fg, int bg, int flags)
{
	(void)text; (void)x; (void)y; (void)fg; (void)bg; (void)flags;
	record.FancyCalls++;
}
void Format_Window_String(char *text, int height, int &width, int &height_out)
{
	(void)text; (void)height;
	record.FormatCalls++;
	width = record.FormatWidth;
	height_out = record.FormatHeight;
}
void Dialog_Box(int x, int y, int w, int h)
{
	(void)x; (void)y; (void)w; (void)h;
	record.DialogCalls++;
}
void Draw_Caption(int text, int x, int y, int w)
{
	(void)text; (void)x; (void)y; (void)w;
	record.CaptionCalls++;
}
void Load_Title_Screen(char const *filename, GraphicBufferClass *page, unsigned char *palette)
{
	(void)filename; (void)page; (void)palette;
	record.LoadTitleCalls++;
}
void Blit_Hid_Page_To_Seen_Buff(void) { record.BlitCalls++; }
void Set_Palette(unsigned char *palette)
{
	(void)palette;
	record.SetPaletteCalls++;
}
void Set_Logic_Page(GraphicBufferClass &page)
{
	LogicPage = &page;
	record.SetLogicPageCalls++;
}
void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Send_Data_To_DDE_Server(char *data, int len, int type)
{
	(void)data;
	record.SendDDECalls++;
	record.SendDDELastLen = len;
	record.SendDDELastType = type;
}
char *Text_String(int id)
{
	static char buffer[32];
	std::snprintf(buffer, sizeof(buffer), "#%d", id);
	return buffer;
}

extern "C" {
void CNC_INTERNET_Seen_Set(int width, int height)
{
	record.SeenWidth = width;
	record.SeenHeight = height;
}
void CNC_INTERNET_ButtonInput_Set(int value) { record.ButtonInput = value; }
void CNC_INTERNET_MessageBox_Set(int result1, int result2)
{
	record.MessageBoxResult1 = result1;
	record.MessageBoxResult2 = result2;
}
void CNC_INTERNET_KeyboardCheck_Set(int value) { record.KeyboardCheckResult = value; }
void CNC_INTERNET_Format_Set(int width, int height)
{
	record.FormatWidth = width;
	record.FormatHeight = height;
}
} /* extern "C" */
