#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// inicodestub.cpp -- recorder definitions for REDALERT/INICODE.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "inicodestub.h"
#include <cstdio>
#include <cstring>

static InicodeStubRecord record;
static WWMessageBoxClass messageBox;
static HouseClass HouseTable[16];

char _staging_buffer[32000];
cnc_ulong ScenarioCRC = 0;
ScenarioClass Scen;
ThemeClass Theme;
SessionClass Session;
HouseClass *PlayerPtr = 0;
MapClass Map;
BaseClass Base;

static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

void BigInt::DERDecode(unsigned char *data)
{
	Limb[0] = Limb[1] = Limb[2] = Limb[3] = 0;
	if (!data) return;
	unsigned int n = data[0];
	if (n > 8) n = 8;
	for (unsigned int i = 0; i < n; i++)
		Limb[0] |= (unsigned long long)data[1 + i] << (8 * i);
}

BigInt BigInt::Decode_ASCII(char const *text)
{
	BigInt r;
	if (text) {
		for (const char *p = text; *p >= '0' && *p <= '9'; p++)
			r.Limb[0] = r.Limb[0] * 10 + (unsigned long long)(*p - '0');
	}
	return r;
}

BigInt BigInt::exp_b_mod_c(BigInt const &exp, BigInt const &mod)
{
	BigInt r;
	unsigned long long m = mod.Limb[0];
	if (m == 0) return r;
	unsigned long long base = Limb[0] % m;
	unsigned long long e = exp.Limb[0];
	unsigned long long acc = 1 % m;
	while (e) {
		if (e & 1) acc = (unsigned long long)(((unsigned __int128)acc * base) % m);
		base = (unsigned long long)(((unsigned __int128)base * base) % m);
		e >>= 1;
	}
	r.Limb[0] = acc;
	return r;
}

void SHAEngine::Hash(void const *data, cnc_long length)
{
	const unsigned char *p = (const unsigned char *)data;
	for (cnc_long i = 0; i < length; i++) HashValue = HashValue * 33 + p[i];
}

int SHAEngine::Result(void *result) const
{
	unsigned char *out = (unsigned char *)result;
	for (int i = 0; i < 20; i++)
		out[i] = (unsigned char)((HashValue >> (8 * (i & 3))) + i * 7);
	return 20;
}

static bool ci_equal(const char *a, const char *b, int n)
{
	for (int i = 0; i < n; i++) {
		if (tolower((unsigned char)a[i]) != tolower((unsigned char)b[i])) return false;
	}
	return true;
}

// Find "key" inside "[section]" of the INI text. On hit copies the
// (trimmed) value into value_out (size bytes) and returns true.
static bool ini_find_value(char const *ini, char const *section, char const *key,
	char *value_out, unsigned int size)
{
	if (!ini || !section || !key) return false;
	int seclen = (int)strlen(section);
	const char *p = ini;
	bool in_section = false;
	while (*p) {
		const char *eol = strchr(p, '\n');
		int linelen = eol ? (int)(eol - p) : (int)strlen(p);
		while (linelen > 0 && (p[linelen - 1] == '\r' || p[linelen - 1] == ' ' || p[linelen - 1] == '\t')) linelen--;
		const char *s = p;
		while (s < p + linelen && (*s == ' ' || *s == '\t')) s++;
		int slen = (int)(p + linelen - s);
		if (slen > 0 && *s == '[') {
			in_section = slen > seclen + 1 && ci_equal(s + 1, section, seclen) && s[1 + seclen] == ']';
		} else if (in_section && slen > 0) {
			const char *eq = NULL;
			for (int i = 0; i < slen; i++) if (s[i] == '=') { eq = s + i; break; }
			if (eq) {
				const char *ke = eq;
				while (ke > s && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				int klen = (int)(ke - s);
				if (klen == (int)strlen(key) && ci_equal(s, key, klen)) {
					const char *v = eq + 1;
					while (v < s + slen && (*v == ' ' || *v == '\t')) v++;
					int vlen = (int)(s + slen - v);
					unsigned int n = (unsigned int)vlen < size - 1 ? (unsigned int)vlen : size - 1;
					memcpy(value_out, v, n);
					value_out[n] = '\0';
					return true;
				}
			}
		}
		if (!eol) break;
		p = eol + 1;
	}
	return false;
}

int WWGetPrivateProfileString(char const *section, char const *key, char const *def,
	char *buffer, unsigned int size, char const *ini)
{
	record.GetStringCalls++;
	if (!buffer || size == 0) return 0;
	buffer[0] = '\0';
	if (!key) {
		// Key-name enumeration (the DIGEST walk): every key name in
		// the section, NUL-separated, terminated by an empty string.
		if (section && ini) {
			int seclen = (int)strlen(section);
			unsigned int used = 0;
			bool in_section = false;
			const char *p = ini;
			while (*p) {
				const char *eol = strchr(p, '\n');
				int linelen = eol ? (int)(eol - p) : (int)strlen(p);
				while (linelen > 0 && (p[linelen - 1] == '\r' || p[linelen - 1] == ' ' || p[linelen - 1] == '\t')) linelen--;
				const char *s = p;
				while (s < p + linelen && (*s == ' ' || *s == '\t')) s++;
				int slen = (int)(p + linelen - s);
				if (slen > 0 && *s == '[') {
					in_section = slen > seclen + 1 && ci_equal(s + 1, section, seclen) && s[1 + seclen] == ']';
				} else if (in_section && slen > 0) {
					const char *eq = NULL;
					for (int i = 0; i < slen; i++) if (s[i] == '=') { eq = s + i; break; }
					if (eq) {
						const char *ke = eq;
						while (ke > s && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
						int klen = (int)(ke - s);
						if (used + (unsigned int)klen + 1 < size) {
							memcpy(buffer + used, s, klen);
							used += (unsigned int)klen;
							buffer[used++] = '\0';
						}
					}
				}
				if (!eol) break;
				p = eol + 1;
			}
			if (used < size) buffer[used] = '\0';
		}
		return (int)strlen(buffer);
	}
	char tmp[1024];
	if (ini_find_value(ini, section, key, tmp, sizeof(tmp))) {
		std::snprintf(buffer, size, "%s", tmp);
	} else if (def) {
		std::snprintf(buffer, size, "%s", def);
	}
	return (int)strlen(buffer);
}

int WWGetPrivateProfileInt(char const *section, char const *key, int def, char const *ini)
{
	record.GetIntCalls++;
	char tmp[1024];
	if (ini_find_value(ini, section, key, tmp, sizeof(tmp)))
		return atoi(tmp);
	return def;
}

void WWMessageBoxClass::Process(int message, int button)
{
	record.MessageBoxCalls++;
	record.LastMsg1 = message;
	record.LastMsg2 = button;
}

WWMessageBoxClass &WWMessageBox(void) { return messageBox; }

CCFileClass::CCFileClass(char const *filename)
{
	FileName[0] = '\0';
	if (filename) std::snprintf(FileName, sizeof(FileName), "%s", filename);
}

cnc_long CCFileClass::Read(void *buffer, cnc_long size)
{
	record.FileReadCalls++;
	cnc_long n = size < record.FileContentLen ? size : record.FileContentLen;
	if (buffer && n > 0) memcpy(buffer, record.FileContent, (size_t)n);
	return n;
}

void CCFileClass::Set_Name(char const *filename)
{
	record.SetNameCalls++;
	FileName[0] = '\0';
	if (filename) std::snprintf(FileName, sizeof(FileName), "%s", filename);
	std::snprintf(record.LastFileName, sizeof(record.LastFileName), "%s", FileName);
}

void CCFileClass::Cache(int size) { (void)size; record.FileCacheCalls++; }
void CCFileClass::Open(int mode) { (void)mode; record.FileOpenCalls++; }

cnc_long CCFileClass::Write(void const *buffer, cnc_long size)
{
	record.FileWriteCalls++;
	if (buffer && size > 0) {
		cnc_long room = (cnc_long)sizeof(record.Written) - record.WrittenLen;
		cnc_long n = size < room ? size : room;
		if (n > 0) memcpy(record.Written + record.WrittenLen, buffer, (size_t)n);
		record.WrittenLen += (int)n;
		return n;
	}
	return 0;
}

void CCFileClass::Close(void) { record.FileCloseCalls++; }

void Add_CRC(cnc_ulong *crc, cnc_ulong value)
{
	record.CRCCalls++;
	if (crc) *crc = (*crc * 33) + value + 1;
}

cnc_ulong Ini_Binary_Version(void) { return record.IniVersion; }

void *Alloc(cnc_ulong size, int flags)
{
	(void)flags;
	record.AllocCalls++;
	return malloc(size);
}

void Free(void *ptr) { free(ptr); }

void Print_Error_End_Exit(char const *message)
{
	record.ErrorExitCalls++;
	record.LastErrorHash = hash_cstr(message);
}

static unsigned int bin_cursor(char *buffer)
{
	unsigned int n;
	memcpy(&n, buffer, sizeof(n));
	return n;
}

static void bin_set_cursor(char *buffer, unsigned int n)
{
	memcpy(buffer, &n, sizeof(n));
}

void Write_Bin_Init(char *buffer, cnc_ulong size)
{
	(void)size;
	if (buffer) bin_set_cursor(buffer, 0);
}

void Write_Bin_String(char const *str, int len, char *buffer)
{
	if (!buffer || !str || len <= 0) return;
	unsigned int cur = bin_cursor(buffer);
	memcpy(buffer + 4 + cur, str, (size_t)len);
	bin_set_cursor(buffer, cur + (unsigned int)len);
}

void Write_Bin_Num(void *ptr, int size, char *buffer)
{
	if (!buffer || !ptr || size <= 0) return;
	unsigned int cur = bin_cursor(buffer);
	memcpy(buffer + 4 + cur, ptr, (size_t)size);
	bin_set_cursor(buffer, cur + (unsigned int)size);
}

int Write_Bin_Length(char *buffer)
{
	if (record.BinLengthFail) return -1;
	if (!buffer) return -1;
	return (int)(4 + bin_cursor(buffer));
}

int ThemeClass::From_Name(char const *name)
{
	record.ThemeCalls++;
	record.LastThemeNameHash = hash_cstr(name);
	return record.ThemeValue;
}

int HouseTypeClass::From_Name(char const *name)
{
	record.HouseFromNameCalls++;
	record.LastHouseNameHash = hash_cstr(name);
	return record.HouseValue;
}

void HouseClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[0]++; }
void TeamTypeClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[1]++; }
void TriggerClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[2]++; }
void TerrainClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[4]++; }
void UnitClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[5]++; }
void AircraftClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[6]++; }
void VesselClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[7]++; }
void InfantryClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[8]++; }
void BuildingClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[9]++; }
void OverlayClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[11]++; }
void SmudgeClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[12]++; }

HouseClass *HouseClass::As_Pointer(int house)
{
	record.PlayerHouseIdx = house;
	int idx = house;
	if (idx < 0 || idx >= 16) idx = 0;
	return &HouseTable[idx];
}

void MapClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[3]++; }

bool MapClass::Read_Binary(char *root, cnc_ulong *crc)
{
	(void)root; (void)crc;
	record.MapBinaryCalls++;
	return record.MapBinaryResult != 0;
}

void BaseClass::Read_INI(char *ini) { (void)ini; record.ReadINICalls[10]++; }

void Call_Back(void) { record.CallBackCalls++; }
void Assign_Houses(void) { record.AssignHousesCalls++; }

unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) return cardinal;
	return (cardinal << 8) / base;
}

unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	unsigned int eax = base * fixed + 0x80;
	if (eax & 0xFF000000) eax = 0xFFFFFF;
	return eax >> 8;
}

extern "C" {
InicodeStubRecord *CNC_INICODE_Record_Get(void) { return &record; }
void CNC_INICODE_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(HouseTable, 0, sizeof(HouseTable));
	memset(_staging_buffer, 0, sizeof(_staging_buffer));
	memset(&Scen, 0, sizeof(Scen));
	memset(&Session, 0, sizeof(Session));
	ScenarioCRC = 0;
	PlayerPtr = 0;
}
void CNC_INICODE_File_Set(char const *content)
{
	record.FileContentLen = 0;
	record.FileContent[0] = '\0';
	if (content) {
		std::snprintf(record.FileContent, sizeof(record.FileContent), "%s", content);
		record.FileContentLen = (int)strlen(record.FileContent);
	}
}
void CNC_INICODE_IniVersion_Set(cnc_ulong value) { record.IniVersion = value; }
void CNC_INICODE_Theme_Set(int value) { record.ThemeValue = value; }
void CNC_INICODE_House_Set(int value) { record.HouseValue = value; }
void CNC_INICODE_MapBinary_Set(int result) { record.MapBinaryResult = result; }
void CNC_INICODE_BinLengthFail_Set(int value) { record.BinLengthFail = value; }
void CNC_INICODE_HouseCredits_Set(int index, cnc_long credits, cnc_long initial)
{
	if (index >= 0 && index < 16) {
		HouseTable[index].Credits = credits;
		HouseTable[index].Control.InitialCredits = initial;
	}
}
} /* extern "C" */
