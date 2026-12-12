#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// vortexstub.cpp -- recorder definitions for REDALERT/VORTEX.CPP closure.
// Translated with the unit; lib.rs mirrors the record accessors.
#include "vortexstub.h"
#include <cstdio>
#include <cstring>

static VortexStubRecord record;
static GraphicBufferClass LogicPageBuffer;
static GraphicViewPortClass LogicPageInstance;
static unsigned char LutData[65536];
static TemplateTypeClass TemplateTable[256];
static SmudgeTypeClass SmudgeTable[256];
static OverlayTypeClass OverlayTable[256];
static ObjectClass ObjectTable[64];
static HouseClass HouseTable[32];
static char LutDummy[8];

MapClass Map;
PaletteClass GamePalette;
GraphicViewPortClass * LogicPage = &LogicPageInstance;
int WindowList[16][4];
int Frame = 0;
bool IsTheaterShape = false;
HouseClass * PlayerPtr = 0;
int DisplayClass::UnitShadow = 0;

int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int dx = Coord_X(coord1) - Coord_X(coord2);
	int dy = Coord_Y(coord1) - Coord_Y(coord2);
	if (dx < 0) dx = -dx;
	if (dy < 0) dy = -dy;
	return dx > dy ? dx + dy / 2 : dy + dx / 2;
}

int Random_Pick(int min, int max)
{
	record.RandomCalls++;
	int v = record.RandomValue;
	if (v < min) v = min;
	if (v > max) v = max;
	return v;
}

Pipe::Pipe(void) : Length(0) { Buffer[0] = 0; }
int Pipe::Put(void const * source, int size)
{
	if (size < 0) size = 0;
	if (Length + size > (int)sizeof(Buffer)) size = (int)sizeof(Buffer) - Length;
	if (size > 0) memcpy(Buffer + Length, source, size);
	Length += size;
	return size;
}
Straw::Straw(void) : Length(0), Pos(0) { Buffer[0] = 0; }
int Straw::Get(void * dest, int size)
{
	int avail = Length - Pos;
	int n = size < avail ? size : avail;
	if (n < 0) n = 0;
	if (n > 0) memcpy(dest, Buffer + Pos, n);
	Pos += n;
	return n;
}

void RGBClass::Adjust(int frac, RGBClass const & target)
{
	int f = frac;
	if (f < 0) f = 0;
	if (f > 256) f = 256;
	R = (unsigned char)(((int)R * f + (int)target.R * (256 - f)) / 256);
	G = (unsigned char)(((int)G * f + (int)target.G * (256 - f)) / 256);
	B = (unsigned char)(((int)B * f + (int)target.B * (256 - f)) / 256);
}
int RGBClass::Difference(RGBClass const & other) const
{
	int dr = (int)R - (int)other.R;
	int dg = (int)G - (int)other.G;
	int db = (int)B - (int)other.B;
	if (dr < 0) dr = -dr;
	if (dg < 0) dg = -dg;
	if (db < 0) db = -db;
	return dr + dg + db;
}
void PaletteClass::Set(void) {}

GraphicBufferClass::GraphicBufferClass(void) : GraphicViewPortClass() { memset(Data, 0, sizeof(Data)); }
GraphicBufferClass::GraphicBufferClass(int width, int height, void *data)
	: GraphicViewPortClass((GraphicBufferClass *)0, 0, 0, width, height)
{
	memset(Data, 0, sizeof(Data));
	(void)data;
}
void GraphicBufferClass::Draw_Stamp(void const *data, int icon, int x, int y, void *remap, int window)
{
	(void)data; (void)icon; (void)x; (void)y; (void)remap; (void)window;
	record.DrawStampCalls++;
}
void GraphicBufferClass::Blit(GraphicViewPortClass &source, int sx, int sy, int dx, int dy, int w, int h, bool transparent)
{
	(void)source; (void)transparent;
	record.BlitCalls++;
	record.LastBlitSX = sx;
	record.LastBlitSY = sy;
	record.LastBlitDX = dx;
	record.LastBlitDY = dy;
	record.LastBlitW = w;
	record.LastBlitH = h;
}

unsigned char * GraphicViewPortClass::Get_Offset(void) { return Buffer ? Buffer->Data : 0; }
GraphicViewPortClass::GraphicViewPortClass(void) : Buffer(0), X(0), Y(0), Width(0), Height(0) {}
GraphicViewPortClass::GraphicViewPortClass(GraphicBufferClass *buffer, int x, int y, int width, int height)
	: Buffer(buffer), X(x), Y(y), Width(width), Height(height) {}
bool GraphicViewPortClass::Lock(void) { record.LockCalls++; return true; }
void GraphicViewPortClass::Unlock(void) {}

GraphicBufferClass * Set_Logic_Page(GraphicBufferClass *page)
{
	GraphicViewPortClass *old = LogicPage;
	LogicPageInstance.Buffer = page;
	LogicPage = &LogicPageInstance;
	return (GraphicBufferClass *)old;
}
GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass *page)
{
	GraphicViewPortClass *old = LogicPage;
	LogicPage = page;
	return old;
}

BufferClass::BufferClass(int size) : Size(size) { memset(Data, 0, sizeof(Data)); }
void BufferClass::To_Page(int x, int y, int width, int height, GraphicViewPortClass &page)
{
	(void)x; (void)y; (void)width; (void)height; (void)page;
	record.ToPageCalls++;
}

CCFileClass::CCFileClass(char const *filename) { if (filename) std::snprintf(FileName, sizeof(FileName), "%s", filename); else FileName[0] = 0; }
CCFileClass::CCFileClass(void) { FileName[0] = 0; }
bool CCFileClass::Is_Available(void) { return record.FileAvailable != 0; }
cnc_long CCFileClass::Read(void *buffer, cnc_long size)
{
	record.FileReadCalls++;
	cnc_long n = size < record.FileFillLen ? size : record.FileFillLen;
	if (buffer && n > 0) memcpy(buffer, record.FileFill, (size_t)n);
	return n;
}
cnc_long CCFileClass::Write(void const *buffer, cnc_long size)
{
	(void)buffer;
	record.FileWriteCalls++;
	return size;
}

void const * MFCD::Retrieve(char const *filename)
{
	(void)filename;
	record.MFCDCalls++;
	if (!record.MFCDPresent) return 0;
	memset(LutData, 0, sizeof(LutData));
	for (int i = 0; i < record.LutFillLen && i < 64; i++) {
		cnc_long v = record.LutFill[i];
		LutData[i * 3] = (unsigned char)(v & 0xFF);
		LutData[i * 3 + 1] = (unsigned char)((v >> 8) & 0xFF);
		LutData[i * 3 + 2] = (unsigned char)((v >> 16) & 0xFF);
	}
	return LutData;
}

void const * TemplateTypeClass::Get_Image_Data(void) const
{
	return record.TemplateImagePresent ? (void const *)LutDummy : 0;
}
TemplateTypeClass const & TemplateTypeClass::As_Reference(int type)
{
	int idx = type & 0xFF;
	TemplateTable[idx].TypeId = type;
	return TemplateTable[idx];
}
void SmudgeTypeClass::Draw_It(int x, int y, int data) const
{
	(void)x; (void)y; (void)data;
	record.SmudgeDrawCalls++;
}
SmudgeTypeClass const & SmudgeTypeClass::As_Reference(int type)
{
	int idx = type & 0xFF;
	SmudgeTable[idx].TypeId = type;
	return SmudgeTable[idx];
}
void const * OverlayTypeClass::Get_Image_Data(void) const { return (void const *)LutDummy; }
OverlayTypeClass const & OverlayTypeClass::As_Reference(int type)
{
	int idx = type & 0xFF;
	OverlayTable[idx].TypeId = type;
	return OverlayTable[idx];
}

void CC_Draw_Shape(void const *data, int frame, int x, int y, int window, int flags, void const *remap, int shadow)
{
	(void)data; (void)x; (void)y; (void)window; (void)flags; (void)remap; (void)shadow;
	record.CCDrawShapeCalls++;
	record.LastShapeFrame = frame;
}

int CellClass::Clear_Icon(void) const { return record.ClearIconValue; }
void CellClass::Redraw_Objects(void) { record.RedrawObjectsCalls++; }

void ObjectClass::Take_Damage(int damage, int distance, int warhead, void *attacker, int force)
{
	(void)warhead; (void)attacker; (void)force;
	record.TakeDamageCalls++;
	record.LastDamage = damage;
	record.LastDamageDist = distance;
}
void TechnoClass::Electric_Zap(TARGET target, int distance, int window, COORDINATE from, unsigned char *remap)
{
	(void)target; (void)distance; (void)window; (void)from; (void)remap;
	record.ElectricZapCalls++;
}
BuildingClass::BuildingClass(int type, HousesType house) : TypeId(type), HouseId(house) {}

TARGET As_Target(COORDINATE coord) { return (TARGET)coord; }
ObjectClass * As_Object(TARGET target)
{
	cnc_long idx = (cnc_long)(uintptr_t)target % 64;
	if (idx < 0) idx += 64;
	return &ObjectTable[idx];
}
bool Target_Legal(TARGET target) { return target != TARGET_NONE; }
void Sound_Effect(int sound, COORDINATE coord)
{
	record.SoundCalls++;
	record.LastSound = sound;
	record.LastSoundCoord = (cnc_long)coord;
}

void * HouseClass::Remap_Table(bool disc, int type)
{
	(void)disc; (void)type;
	return (void *)LutDummy;
}
HouseClass * HouseClass::As_Pointer(HousesType house)
{
	int idx = (int)house;
	if (idx < 0 || idx >= 32) return 0;
	return &HouseTable[idx];
}

void MapClass::Coord_To_Pixel(COORDINATE coord, int &x, int &y)
{
	x = Lepton_To_Pixel(Coord_X(coord));
	y = Lepton_To_Pixel(Coord_Y(coord));
}
void MapClass::Flag_To_Redraw(bool redraw)
{
	(void)redraw;
	record.FlagRedrawCalls++;
}

extern "C" {
VortexStubRecord *CNC_VORTEX_Record_Get(void) { return &record; }
void CNC_VORTEX_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(&Map, 0, sizeof(Map));
	memset(&GamePalette, 0, sizeof(GamePalette));
	memset(WindowList, 0, sizeof(WindowList));
	memset(ObjectTable, 0, sizeof(ObjectTable));
	for (int i = 0; i < 64; i++) ObjectTable[i].IsActive = true;
	memset(HouseTable, 0, sizeof(HouseTable));
	Frame = 0;
	PlayerPtr = 0;
	IsTheaterShape = false;
	LogicPageInstance.Buffer = &LogicPageBuffer;
	LogicPageInstance.X = 0;
	LogicPageInstance.Y = 0;
	LogicPageInstance.Width = 0;
	LogicPageInstance.Height = 0;
	LogicPage = &LogicPageInstance;
}
void CNC_VORTEX_Random_Set(int value) { record.RandomValue = value; }
void CNC_VORTEX_Frame_Set(int value) { record.FrameValue = value; Frame = value; }
void CNC_VORTEX_MFCD_Set(int present) { record.MFCDPresent = present; }
void CNC_VORTEX_TemplateImage_Set(int present) { record.TemplateImagePresent = present; }
void CNC_VORTEX_File_Set(int available, unsigned char const *fill, int fill_len)
{
	record.FileAvailable = available;
	record.FileFillLen = 0;
	if (fill && fill_len > 0) {
		int n = fill_len > 4096 ? 4096 : fill_len;
		memcpy(record.FileFill, fill, (size_t)n);
		record.FileFillLen = n;
	}
}
void CNC_VORTEX_ClearIcon_Set(int value) { record.ClearIconValue = value; }
} /* extern "C" */
