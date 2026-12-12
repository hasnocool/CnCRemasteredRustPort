#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The out-of-unit state the template closure carries, plus the shipped INI
// scanner and the concrete pool storage.
#include "template.h"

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

IconSetStub TemplateIconSetData = {4, {0}};
TemplateTypeClass TemplateTypeRecords[TEMPLATE_TYPE_CAP];
char * TemplateStrtokState = NULL;
static bool TemplateTypesReady = false;

void Template_Type_Pool_Init(void)
{
	if (TemplateTypesReady) return;
	TemplateTypesReady = true;
	char const *names[TEMPLATE_TYPE_CAP] = {"CLEAR1", "WATER", "WATER2"};
	int width[TEMPLATE_TYPE_CAP] = {1, 1, 1};
	int height[TEMPLATE_TYPE_CAP] = {1, 1, 1};
	LandType land[TEMPLATE_TYPE_CAP] = {LAND_CLEAR, LAND_WATER, LAND_WATER};
	for (int i = 0; i < TEMPLATE_TYPE_CAP; i++) {
		TemplateTypeClass &t = TemplateTypeRecords[i];
		t.Type = (TemplateType)i;
		t.Width = (unsigned char)width[i];
		t.Height = (unsigned char)height[i];
		t.Land = land[i];
		t.ImageData = &TemplateIconSetData;
		if (i < 3) t.Set_Name(names[i]);
	}
}

static bool stub_streq_nocase(char const *a, char const *b)
{
	if (!a || !b) return (a == b);
	for (int i = 0; ; i++) {
		char ca = a[i], cb = b[i];
		if (ca >= 'A' && ca <= 'Z') ca = (char)(ca - 'A' + 'a');
		if (cb >= 'A' && cb <= 'Z') cb = (char)(cb - 'A' + 'a');
		if (ca != cb) return (false);
		if (ca == '\0') return (true);
	}
}

TemplateType TemplateTypeClass::From_Name(char const *name)
{
	Template_Type_Pool_Init();
	for (int i = 0; i < TEMPLATE_TYPE_CAP; i++) {
		if (stub_streq_nocase(TemplateTypeRecords[i].IniName, name)) {
			return ((TemplateType)i);
		}
	}
	return (TEMPLATE_NONE);
}

TemplateTypeClass const & TemplateTypeClass::As_Reference(TemplateType type)
{
	Template_Type_Pool_Init();
	int index = (int)type;
	if (index < 0 || index >= TEMPLATE_TYPE_CAP) index = 0;
	return (TemplateTypeRecords[index]);
}

bool GameActive = false;
int ScenarioInit = 0;
cnc_long ShapeBufferSize = 65536;
TemplateHeapClass Templates;
MapClass Map;

alignas(TemplateClass) static unsigned char TemplatePool[sizeof(TemplateClass) * TEMPLATE_POOL_CAP];

void CNC_Template_Delete_This(TemplateClass *object)
{
	if (object != NULL) {
		object->~TemplateClass();
		TemplateClass::operator delete(object);
	}
}

extern "C" void CNC_TemplateCpp_Pool_Init(void)
{
	Templates.Set_Heap(TemplatePool, TEMPLATE_POOL_CAP, (int)sizeof(TemplateClass));
}

extern "C" void * CNC_TemplateCpp_Pool_Slot(int index)
{
	if (index < 0 || index >= TEMPLATE_POOL_CAP) return (0);
	return ((void *)(TemplatePool + (size_t)index * sizeof(TemplateClass)));
}
