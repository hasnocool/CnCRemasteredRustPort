#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The out-of-unit state the overlay closure carries, plus the shipped INI
// scanner and the concrete pool storage.
#include "overlay.h"

static char * stub_strupr(char *s)
{
	for (char *p = s; p && *p; p++) {
		if (*p >= 'a' && *p <= 'z') *p = (char)(*p - 'a' + 'A');
	}
	return (s);
}

static int stub_memicmp(char const *a, char const *b, int n)
{
	for (int i = 0; i < n; i++) {
		char ca = a[i];
		char cb = b[i];
		if (ca >= 'A' && ca <= 'Z') ca = (char)(ca - 'A' + 'a');
		if (cb >= 'A' && cb <= 'Z') cb = (char)(cb - 'A' + 'a');
		if (ca != cb) return ((int)(unsigned char)ca - (int)(unsigned char)cb);
		if (ca == '\0') return (0);
	}
	return (0);
}

static int stub_isspace(char c)
{
	return (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f' || c == '\v');
}

static char * stub_strtrim(char *s)
{
	if (!s) return (s);
	char *start = s;
	while (*start && stub_isspace(*start)) start++;
	char *end = start;
	while (*end) end++;
	while (end > start && stub_isspace(end[-1])) end--;
	int len = (int)(end - start);
	if (start != s) memmove(s, start, (size_t)len);
	s[len] = '\0';
	return (s);
}

static int stub_stricmp(char const *a, char const *b)
{
	for (int i = 0; ; i++) {
		char ca = a[i];
		char cb = b[i];
		if (ca >= 'A' && ca <= 'Z') ca = (char)(ca - 'A' + 'a');
		if (cb >= 'A' && cb <= 'Z') cb = (char)(cb - 'A' + 'a');
		if (ca != cb) return ((int)(unsigned char)ca - (int)(unsigned char)cb);
		if (ca == '\0') return (0);
	}
}

char * WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *retbuffer, int retlen, char *profile)
{
	char *workptr, *altworkptr;
	char sec[50];
	char *retval;
	char *next;
	char c, c2;
	int len;
	int entrylen;
	char *orig_retbuf = 0;

	if (retbuffer) {
		if (def) strncpy(retbuffer, def, retlen);
		retbuffer[retlen-1] = '\0';
		orig_retbuf = retbuffer;
	}
	if (!profile || !section) return (retbuffer);

	sprintf(sec, "[%s]", section);
	stub_strupr(sec);
	len = (int)strlen(sec);
	retval = profile;
	workptr = profile;
	for (;;) {
		workptr = strchr(workptr, '[');
		if (!workptr) return (NULL);
		if (workptr == profile) c = '\n';
		else c = *(workptr-1);
		if (stub_memicmp(workptr, sec, len) == 0 && c == '\n') {
			workptr += len;
			while (stub_isspace(*workptr)) workptr++;
			if (workptr - profile > 4) {
				if (*(workptr-1) == '\n' && *(workptr-3) == '\n') workptr -= 2;
			}
			next = strchr(workptr, '[');
			for (;;) {
				if (next) {
					c = *(next-1);
					if (c == '\n') {
						if (*(next-1) == '\n' && *(next-3) == '\n') next -= 2;
						break;
					}
					next = strchr(next+1, '[');
				} else {
					next = workptr + strlen(workptr) - 1;
					break;
				}
			}
			if (entry) {
				retval = workptr;
				entrylen = (int)strlen(entry);
				for (;;) {
					workptr = strchr(workptr, *entry);
					if (!workptr || workptr >= next) return (NULL);
					c = *(workptr-1);
					c2 = *(workptr+entrylen);
					if (stub_memicmp(workptr, entry, entrylen) == 0
					    && c == '\n' && (c2 == '=' || stub_isspace(c2))) {
						retval = workptr;
						workptr += entrylen;
						workptr = strchr(workptr, '=');
						if (workptr) altworkptr = strchr(workptr, '\r');
						if (workptr == NULL || altworkptr < workptr) return (retval);
						workptr++;
						while (stub_isspace(*workptr)) {
							if (workptr >= altworkptr) return (retval);
							workptr++;
						}
						len = (int)(altworkptr - workptr);
						if (len > retlen-1) len = retlen-1;
						if (retbuffer) {
							memcpy(retbuffer, workptr, (size_t)len);
							*(retbuffer + len) = '\0';
							stub_strtrim(retbuffer);
						}
						return (retval);
					}
					workptr++;
				}
			} else {
				retval = workptr;
				if (retbuffer) {
					while (workptr && workptr < next) {
						altworkptr = strchr(workptr, '=');
						if (altworkptr && altworkptr < next) {
							int length = (int)(altworkptr - workptr);
							if (retbuffer - orig_retbuf + length + 3 < retlen) {
								memcpy(retbuffer, workptr, (size_t)length);
								*(retbuffer+length) = '\0';
								stub_strtrim(retbuffer);
								retbuffer += strlen(retbuffer) + 1;
							} else break;
							workptr = strchr(altworkptr, '\n');
							if (!workptr) break;
							workptr++;
						} else break;
					}
					*retbuffer++ = '\0';
					*retbuffer++ = '\0';
				}
				break;
			}
		} else workptr++;
	}
	return (retval);
}

bool WWWritePrivateProfileString(char const *section, char const *entry,
	char const *string, char *profile)
{
	char buffer[250];
	char *offset;
	char *next;
	char c;

	if (!profile || !section) return (true);
	offset = WWGetPrivateProfileString(section, NULL, NULL, NULL, 0, profile);
	if (!offset && entry) {
		sprintf(buffer, "\r\n[%s]\r\n", section);
		strcat(profile, buffer);
	}
	if (offset && !entry) {
		next = strchr(offset, '[');
		for (;;) {
			if (next) {
				c = *(next-1);
				if (c == '\n') {
					if (*(next-1) == '\n' && *(next-3) == '\n') next -= 2;
					break;
				}
				next = strchr(next+1, '[');
			} else {
				next = offset + strlen(offset);
				break;
			}
		}
		strcpy(offset, next);
		return (true);
	}
	offset = WWGetPrivateProfileString(section, entry, NULL, NULL, 0, profile);
	if (offset) {
		int eol = (int)strcspn(offset, "\n");
		if (eol) strcpy(offset, offset + eol + 1);
	} else {
		offset = WWGetPrivateProfileString(section, NULL, NULL, NULL, 0, profile);
	}
	if (entry && string) {
		sprintf(buffer, "%s=%s\r\n", entry, string);
		memmove(offset+strlen(buffer), offset, strlen(offset)+1);
		memcpy(offset, buffer, strlen(buffer));
	}
	return (true);
}

/* `CONST.CPP:261-276`'s `Build` column, in the shipped land order. */
GroundType const Ground[LAND_COUNT] = {
	{66,  {0,0,0,0,0,0,0}, true},	// LAND_CLEAR
	{68,  {0,0,0,0,0,0,0}, true},	// LAND_ROAD
	{0,   {0,0,0,0,0,0,0}, false},	// LAND_WATER
	{0,   {0,0,0,0,0,0,0}, false},	// LAND_ROCK
	{0,   {0,0,0,0,0,0,0}, false},	// LAND_WALL
	{143, {0,0,0,0,0,0,0}, false},	// LAND_TIBERIUM
	{66,  {0,0,0,0,0,0,0}, false},	// LAND_BEACH
};

/* `GLOBALS.CPP`'s reached globals. */
bool GameActive = false;
int ScenarioInit = 0;
cnc_long ShapeBufferSize = 65536;
GameType GameToPlay = GAME_NORMAL;
int CrateCount = 0;
SpecialClass Special;

MapClass Map;
OverlayHeapClass Overlays;
char * OverlayStrtokState = NULL;

/* The shipped overlay type table (`ODATA.CPP:51-595`), reduced to the fields
** this closure reads. */
struct OverlayTypeInit {
	OverlayType Type;
	char const *Name;
	LandType Land;
	bool IsWall;
	bool IsCrate;
	bool IsCrushable;
};

static OverlayTypeInit const OverlayTypeTable[OVERLAY_COUNT] = {
	{OVERLAY_CONCRETE,     "CONC",   LAND_ROAD,     false, false, false},
	{OVERLAY_SANDBAG_WALL, "SBAG",   LAND_WALL,     true,  false, false},
	{OVERLAY_CYCLONE_WALL, "CYCL",   LAND_WALL,     true,  false, true},
	{OVERLAY_BRICK_WALL,   "BRIK",   LAND_WALL,     true,  false, false},
	{OVERLAY_BARBWIRE_WALL,"BARB",   LAND_WALL,     true,  false, true},
	{OVERLAY_WOOD_WALL,    "WOOD",   LAND_WALL,     true,  false, true},
	{OVERLAY_TIBERIUM1,    "TI1",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM2,    "TI2",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM3,    "TI3",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM4,    "TI4",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM5,    "TI5",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM6,    "TI6",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM7,    "TI7",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM8,    "TI8",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM9,    "TI9",    LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM10,   "TI10",   LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM11,   "TI11",   LAND_TIBERIUM, false, false, false},
	{OVERLAY_TIBERIUM12,   "TI12",   LAND_TIBERIUM, false, false, false},
	{OVERLAY_ROAD,         "ROAD",   LAND_ROAD,     false, false, false},
	{OVERLAY_SQUISH,       "SQUISH", LAND_CLEAR,    false, false, false},
	{OVERLAY_V12,          "V12",    LAND_ROCK,     false, false, true},
	{OVERLAY_V13,          "V13",    LAND_ROCK,     false, false, true},
	{OVERLAY_V14,          "V14",    LAND_ROCK,     false, false, true},
	{OVERLAY_V15,          "V15",    LAND_ROCK,     false, false, true},
	{OVERLAY_V16,          "V16",    LAND_ROCK,     false, false, true},
	{OVERLAY_V17,          "V17",    LAND_ROCK,     false, false, true},
	{OVERLAY_V18,          "V18",    LAND_ROCK,     false, false, true},
	{OVERLAY_FLAG_SPOT,    "FPLS",   LAND_CLEAR,    false, false, false},
	{OVERLAY_WOOD_CRATE,   "WCRATE", LAND_CLEAR,    false, true,  false},
	{OVERLAY_STEEL_CRATE,  "SCRATE", LAND_CLEAR,    false, true,  false},
};

OverlayTypeClass OverlayTypeRecords[OVERLAY_COUNT];

static bool OverlayTypesReady = false;

void Overlay_Type_Pool_Init(void)
{
	if (OverlayTypesReady) return;
	OverlayTypesReady = true;
	for (int i = 0; i < OVERLAY_COUNT; i++) {
		OverlayTypeRecords[i].Type = OverlayTypeTable[i].Type;
		OverlayTypeRecords[i].Land = OverlayTypeTable[i].Land;
		OverlayTypeRecords[i].IsWall = OverlayTypeTable[i].IsWall;
		OverlayTypeRecords[i].IsCrate = OverlayTypeTable[i].IsCrate;
		OverlayTypeRecords[i].IsCrushable = OverlayTypeTable[i].IsCrushable;
		OverlayTypeRecords[i].Set_Name(OverlayTypeTable[i].Name);
	}
}

OverlayTypeClass const & OverlayTypeClass::As_Reference(OverlayType type)
{
	Overlay_Type_Pool_Init();
	int index = (int)type;
	if (index < 0 || index >= OVERLAY_COUNT) index = 0;
	return (OverlayTypeRecords[index]);
}

OverlayType OverlayTypeClass::From_Name(char const *name)
{
	if (name) {
		for (int index = 0; index < OVERLAY_COUNT; index++) {
			if (stub_stricmp(As_Reference((OverlayType)index).IniName, name) == 0) {
				return ((OverlayType)index);
			}
		}
	}
	return (OVERLAY_NONE);
}

/* `ABSTRACT.H:110-120`: the shipped pointer codecs are empty for an object
** with no coded pointers. */
void OverlayClass::Code_Pointers(void) {}
void OverlayClass::Decode_Pointers(void) {}

bool OverlayTypeClass::Create_And_Place(CELL cell, HousesType) const
{
	/* The shipped new-expression answers null when the transitory pool
	** (`OVERLAY_MAX` 1) is full; the pool state is tested first so the
	** constructor is not entered on a null slot. */
	if (Overlays.ActiveCount >= Overlays.TotalCount) {
		return (false);
	}
	if (new OverlayClass(Type, cell)) {
		return (true);
	}
	return (false);
}

alignas(OverlayClass) static unsigned char OverlayPool[sizeof(OverlayClass) * OVERLAY_POOL_CAP];

void CNC_Overlay_Delete_This(OverlayClass *object)
{
	if (object != NULL) {
		object->~OverlayClass();
		OverlayClass::operator delete(object);
	}
}

extern "C" void CNC_OverlayCpp_Pool_Init(void)
{
	Overlays.Set_Heap(OverlayPool, OVERLAY_MAX, (int)sizeof(OverlayClass));
}

extern "C" void * CNC_OverlayCpp_Pool_Slot(int index)
{
	if (index < 0 || index >= OVERLAY_POOL_CAP) return (0);
	return ((void *)(OverlayPool + (size_t)index * sizeof(OverlayClass)));
}
