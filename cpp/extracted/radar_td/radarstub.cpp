// The scripted environment for `radar.cpp`: real pixel pages, the
// recorder event log, the shipped-formula coordinate helpers, and the
// house/session/object pools both sides share. See `radarstub.h` for
// the closure rationale.

#include "radar_td.h"

static CNC_Radar_Record CNC_Record;
static int CNC_NextBufferId = 0;
static int CNC_MouseX = 0;
static int CNC_MouseY = 0;
static int CNC_LogicXPos = 0;
static int CNC_LogicYPos = 0;
static int CNC_DisplayMapResult = 1;
static ObjectClass * CNC_ScriptedCellObject = 0;

static int CNC_Hash(char const * text)
{
	unsigned int hash = 5381;
	if (!text) return 0;
	while (*text) {
		hash = hash * 33 + (unsigned char)*text;
		text++;
	}
	return (int)(hash & 0x7fffffff);
}

static void CNC_Rec(int code, int a, int b, int c, int d, int e)
{
	if (CNC_Record.EventsCount < 8192) {
		CNC_Radar_Event * ev = &CNC_Record.Events[CNC_Record.EventsCount];
		ev->Code = code;
		ev->A = a;
		ev->B = b;
		ev->C = c;
		ev->D = d;
		ev->E = e;
		CNC_Record.EventsCount++;
	} else {
		CNC_Record.Overflow++;
	}
}

static void CNC_Ensure(GraphicViewPortClass * page)
{
	if (!page->Pixels) {
		if (page->Width <= 0) page->Width = 640;
		if (page->Height <= 0) page->Height = 400;
		page->Pixels = new unsigned char[page->Width * page->Height];
		memset(page->Pixels, 0, page->Width * page->Height);
	}
}

GraphicViewPortClass::GraphicViewPortClass(void)
	: Width(640), Height(400), Pixels(0), CNC_ID(CNC_NextBufferId++), XPos(0), YPos(0), BackWidth(0)
{
	CNC_Ensure(this);
}

GraphicViewPortClass::GraphicViewPortClass(int w, int h)
	: Width(w), Height(h), Pixels(0), CNC_ID(CNC_NextBufferId++), XPos(0), YPos(0), BackWidth(0)
{
	CNC_Ensure(this);
}

GraphicViewPortClass::GraphicViewPortClass(void * buffer, int x, int y, int w, int h)
	: Width(w), Height(h), Pixels(0), CNC_ID(CNC_NextBufferId++), XPos(x), YPos(y), BackWidth(0)
{
	GraphicBufferClass * base = (GraphicBufferClass *)buffer;
	if (base) {
		CNC_Ensure(base);
		Pixels = base->Pixels;
		BackWidth = base->Width;
	} else {
		CNC_Ensure(this);
	}
}

GraphicBufferClass::GraphicBufferClass(void)
{
}

GraphicBufferClass::GraphicBufferClass(int w, int h)
{
	Width = w;
	Height = h;
}

GraphicBufferClass::GraphicBufferClass(int w, int h, void * buffer)
{
	(void)buffer;
	Width = w;
	Height = h;
}

GraphicBufferClass::GraphicBufferClass(int w, int h, GBC_Enum flags)
{
	(void)flags;
	Width = w;
	Height = h;
}

GraphicBufferClass::~GraphicBufferClass(void)
{
	CNC_Rec(EV_DeleteBuffer, CNC_ID, Width, Height, 0, 0);
	if (BackWidth == 0) delete[] Pixels;
	Pixels = 0;
}

int GraphicViewPortClass::Get_Width(void)
{
	return Width;
}

int GraphicViewPortClass::Get_Height(void)
{
	return Height;
}

int GraphicViewPortClass::Get_XPos(void)
{
	return XPos;
}

int GraphicViewPortClass::Get_YPos(void)
{
	return YPos;
}

GraphicBufferClass * GraphicViewPortClass::Get_Graphic_Buffer(void)
{
	return (GraphicBufferClass *)this;
}

int GraphicBufferClass::Get_IsDirectDraw(void)
{
	return 0;
}

int GraphicViewPortClass::Get_Pixel(int x, int y)
{
	CNC_Ensure(this);
	if (BackWidth > 0) {
		int bx = XPos + x;
		int by = YPos + y;
		if (bx < 0 || by < 0 || bx >= BackWidth) return 0;
		return Pixels[by * BackWidth + bx];
	}
	if (x < 0 || y < 0 || x >= Width || y >= Height) return 0;
	return Pixels[y * Width + x];
}

static void CNC_PutRaw(GraphicViewPortClass * page, int x, int y, int color)
{
	CNC_Ensure(page);
	if (page->BackWidth > 0) {
		int bx = page->XPos + x;
		int by = page->YPos + y;
		if (bx < 0 || by < 0 || bx >= page->BackWidth) return;
		page->Pixels[by * page->BackWidth + bx] = (unsigned char)color;
		return;
	}
	if (x < 0 || y < 0 || x >= page->Width || y >= page->Height) return;
	page->Pixels[y * page->Width + x] = (unsigned char)color;
}

void GraphicViewPortClass::Put_Pixel(int x, int y, int color)
{
	CNC_Rec(EV_PutPixel, CNC_ID, x, y, color, 0);
	CNC_PutRaw(this, x, y, color);
}

void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	int x, y;
	CNC_Rec(EV_FillRect, CNC_ID, x1, y1, x2, y2);
	CNC_Rec(EV_PutPixel, color, 0, 0, 0, 0);
	if (x2 < x1) { int t = x1; x1 = x2; x2 = t; }
	if (y2 < y1) { int t = y1; y1 = y2; y2 = t; }
	for (y = y1; y <= y2; y++) {
		for (x = x1; x <= x2; x++) {
			CNC_PutRaw(this, x, y, color);
		}
	}
}

void GraphicViewPortClass::Draw_Line(int x1, int y1, int x2, int y2, int color)
{
	int dx = x2 > x1 ? x2 - x1 : x1 - x2;
	int dy = y2 > y1 ? y2 - y1 : y1 - y2;
	int sx = x1 < x2 ? 1 : -1;
	int sy = y1 < y2 ? 1 : -1;
	int err = dx - dy;
	int x = x1;
	int y = y1;
	CNC_Rec(EV_DrawLine, x1, y1, x2, y2, color);
	for (;;) {
		CNC_PutRaw(this, x, y, color);
		if (x == x2 && y == y2) break;
		int e2 = 2 * err;
		if (e2 > -dy) { err -= dy; x += sx; }
		if (e2 < dx) { err += dx; y += sy; }
	}
}

void GraphicViewPortClass::Draw_Rect(int x1, int y1, int x2, int y2, int color)
{
	CNC_Rec(EV_DrawRect, x1, y1, x2, y2, color);
	Draw_Line(x1, y1, x2, y1, color);
	Draw_Line(x2, y1, x2, y2, color);
	Draw_Line(x2, y2, x1, y2, color);
	Draw_Line(x1, y2, x1, y1, color);
}

void GraphicViewPortClass::Clear(void)
{
	int x, y;
	CNC_Ensure(this);
	CNC_Rec(EV_Clear, CNC_ID, Width, Height, 0, 0);
	if (BackWidth > 0) {
		for (y = 0; y < Height; y++) {
			for (x = 0; x < Width; x++) {
				CNC_PutRaw(this, x, y, 0);
			}
		}
		return;
	}
	memset(Pixels, 0, Width * Height);
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h)
{
	int x, y;
	CNC_Ensure(this);
	CNC_Ensure(&dest);
	CNC_Rec(EV_Blit, CNC_ID, dest.CNC_ID, sx, sy, dx);
	CNC_Rec(EV_BlitWhole, dy, w, h, 0, 0);
	for (y = 0; y < h; y++) {
		int yy = sy + y;
		int dy2 = dy + y;
		if (yy < 0 || dy2 < 0 || yy >= Height || dy2 >= dest.Height) continue;
		for (x = 0; x < w; x++) {
			int xx = sx + x;
			int dx2 = dx + x;
			if (xx < 0 || dx2 < 0 || xx >= Width || dx2 >= dest.Width) continue;
			dest.Pixels[dy2 * dest.Width + dx2] = Pixels[yy * Width + xx];
		}
	}
}

void GraphicViewPortClass::Blit(GraphicViewPortClass & dest)
{
	int w = Width < dest.Width ? Width : dest.Width;
	int h = Height < dest.Height ? Height : dest.Height;
	Blit(dest, 0, 0, 0, 0, w, h);
}

static int CNC_TableClass(char * table)
{
	if (!table) return 0;
	if (table == (char *)&FadingBrighten[0]) return 1;
	if (table == (char *)&FadingShade[0]) return 2;
	if (table == (char *)&FadingYellow[0]) return 3;
	return 9;
}

static void CNC_ScaleImpl(GraphicViewPortClass * page, GraphicViewPortClass & dest,
	int sx, int sy, int dx, int dy, int w, int h, int scalex, int scaley, char * table)
{
	int ox, oy;
	CNC_Ensure(page);
	CNC_Ensure(&dest);
	CNC_Rec(EV_Scale, page->Width * 1000 + page->Height, dest.CNC_ID, dx, dy, w);
	CNC_Rec(EV_BlitWhole, h, scalex, scaley, CNC_TableClass(table), 0);
	if (scalex <= 0) scalex = 1;
	if (scaley <= 0) scaley = 1;
	for (oy = 0; oy < h * scaley; oy++) {
		for (ox = 0; ox < w * scalex; ox++) {
			int xx = sx + ox / scalex;
			int yy = sy + oy / scaley;
			int dx2 = dx + ox;
			int dy2 = dy + oy;
			unsigned char value;
			if (xx < 0 || yy < 0 || xx >= page->Width || yy >= page->Height) continue;
			if (dx2 < 0 || dy2 < 0 || dx2 >= dest.Width || dy2 >= dest.Height) continue;
			value = page->Pixels[yy * page->Width + xx];
			if (table) value = (unsigned char)table[value];
			dest.Pixels[dy2 * dest.Width + dx2] = value;
		}
	}
}

void GraphicViewPortClass::Scale(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, int scalex, int scaley, int flag)
{
	(void)flag;
	CNC_ScaleImpl(this, dest, sx, sy, dx, dy, w, h, scalex, scaley, 0);
}

void GraphicViewPortClass::Scale(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, int scalex, int scaley, int flag, char * table)
{
	(void)flag;
	CNC_ScaleImpl(this, dest, sx, sy, dx, dy, w, h, scalex, scaley, table);
}

int GraphicViewPortClass::Lock(void)
{
	CNC_Ensure(this);
	return 1;
}

void GraphicViewPortClass::Unlock(void)
{
}

int GraphicViewPortClass::Init(int w, int h, void * buffer, int size, GBC_Enum flags)
{
	(void)buffer;
	(void)size;
	(void)flags;
	if (Pixels && BackWidth == 0) delete[] Pixels;
	Width = w;
	Height = h;
	Pixels = 0;
	CNC_Ensure(this);
	return 1;
}

GraphicViewPortClass SeenBuff;
GraphicBufferClass HidPage;
GraphicViewPortClass * LogicPage = &HidPage;

GraphicViewPortClass * Set_Logic_Page(GraphicBufferClass & page)
{
	GraphicViewPortClass * prev = LogicPage;
	CNC_Rec(EV_SetLogicPage, page.CNC_ID, prev ? prev->CNC_ID : -1, 0, 0, 0);
	LogicPage = &page;
	return prev;
}

GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass * page)
{
	GraphicViewPortClass * prev = LogicPage;
	CNC_Rec(EV_SetLogicPage, page ? page->CNC_ID : -1, prev ? prev->CNC_ID : -1, 0, 0, 0);
	LogicPage = page;
	return prev;
}

void Draw_Box(int x, int y, int w, int h, int style, bool flag)
{
	CNC_Rec(EV_DrawRect, x, y, w, h, style + (flag ? 1000 : 0));
}

void Buffer_To_Page(int sx, int sy, int w, int h, unsigned char const * src, GraphicBufferClass & dest)
{
	int x, y;
	unsigned int hash = 0;
	CNC_Ensure(&dest);
	for (y = 0; y < h; y++) {
		for (x = 0; x < w; x++) {
			unsigned char value = src ? src[y * w + x] : 0;
			hash = hash * 33 + value;
			if (sx + x >= 0 && sy + y >= 0 && sx + x < dest.Width && sy + y < dest.Height) {
				dest.Pixels[(sy + y) * dest.Width + (sx + x)] = value;
			}
		}
	}
	CNC_Rec(EV_BufferToPage, 0, sx, sy, (int)(hash & 0x7fffffff), w + (h << 16));
}

void CC_Draw_Shape(void const * shape, int frame, int x, int y, int window, int flags)
{
	CNC_Rec(EV_CCDrawShape, shape ? 1 : 0, frame, x, y, window + (flags << 8));
}

char const * Text_String(int id)
{
	static char buffer[32];
	sprintf(buffer, "T%d", id);
	return buffer;
}

int itoa(int value, char * buffer, int radix)
{
	char tmp[32];
	int i = 0;
	int j = 0;
	bool neg = false;
	unsigned int v;
	(void)radix;
	if (!buffer) return 0;
	if (value < 0) {
		neg = true;
		v = (unsigned int)(-(value + 1)) + 1;
	} else {
		v = (unsigned int)value;
	}
	do {
		tmp[i++] = (char)('0' + (v % 10));
		v /= 10;
	} while (v > 0);
	if (neg) buffer[j++] = '-';
	while (i > 0) buffer[j++] = tmp[--i];
	buffer[j] = 0;
	return value;
}

unsigned char FadingBrighten[256];
unsigned char FadingGreen[256];
unsigned char FadingShade[256];
unsigned char FadingYellow[256];
bool Debug_Unshroud = false;
int OverlappedVideoBlits = 1;

static KeyboardClass CNC_KeyboardObject;
KeyboardClass * Keyboard = &CNC_KeyboardObject;
KeyboardClass * _Kbd = &CNC_KeyboardObject;

int Get_Mouse_X(void)
{
	return CNC_MouseX;
}

int Get_Mouse_Y(void)
{
	return CNC_MouseY;
}

// Coordinate helpers: the shipped `INLINE.H` arithmetic (little-endian
// layout: CELL packs X in bits 0-6 and Y in bits 7-13; COORDINATE packs
// the X lepton in the low 16 bits, its cell byte above the lepton byte).

CELL XY_Cell(int x, int y)
{
	return (CELL)((x & 0x3F) | ((y & 0x3F) << 6));
}

int Cell_X(CELL cell)
{
	return cell & 0x3F;
}

int Cell_Y(CELL cell)
{
	return (cell >> 6) & 0x3F;
}

CELL Coord_Cell(COORDINATE coord)
{
	return XY_Cell((int)((coord >> 8) & 0xFF), (int)((coord >> 24) & 0xFF));
}

COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)((Cell_X(cell) << 8) | (CELL_LEPTON_W / 2));
	unsigned int y = (unsigned int)((Cell_Y(cell) << 8) | (CELL_LEPTON_H / 2));
	return (COORDINATE)(x | (y << 16));
}

COORDINATE XY_Coord(int xlepton, int ylepton)
{
	return (COORDINATE)(((unsigned int)xlepton & 0xFFFF) |
		(((unsigned int)ylepton & 0xFFFF) << 16));
}

int Coord_XLepton(COORDINATE coord)
{
	return (int)(coord & 0xFF);
}

int Coord_YLepton(COORDINATE coord)
{
	return (int)((coord >> 16) & 0xFF);
}

int Coord_XCell(COORDINATE coord)
{
	return (int)((coord >> 8) & 0xFF);
}

int Coord_YCell(COORDINATE coord)
{
	return (int)((coord >> 24) & 0xFF);
}

int Lepton_To_Cell(int lepton)
{
	unsigned int value = (unsigned int)(unsigned short)lepton;
	int cell = (int)((value >> 8) & 0xFF);
	if ((value & 0xFF) >= (CELL_LEPTON_W / 2)) cell++;
	return cell;
}

int Lepton_To_Pixel(int lepton)
{
	int value = (int)(short)(unsigned short)lepton;
	return ((value * ICON_PIXEL_W) + (CELL_LEPTON_W / 2) -
		((value < 0) ? (CELL_LEPTON_W - 1) : 0)) / CELL_LEPTON_W;
}

int Pixel_To_Lepton(int pixel)
{
	return (((pixel * CELL_LEPTON_W) + (ICON_PIXEL_W / 2) -
		((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}

COORDINATE Coord_Add(COORDINATE a, COORDINATE b)
{
	unsigned int x = (unsigned int)(unsigned short)(
		(int)(short)(a & 0xFFFF) + (int)(short)(b & 0xFFFF));
	unsigned int y = (unsigned int)(unsigned short)(
		(int)(short)((a >> 16) & 0xFFFF) + (int)(short)((b >> 16) & 0xFFFF));
	return (COORDINATE)(x | (y << 16));
}

void Confine_Rect(int * x, int * y, int dw, int dh, int width, int height)
{
	if (!x || !y) return;
	if (*x < 0) *x = 0;
	if (*y < 0) *y = 0;
	if (*x + dw > width) *x = width - dw;
	if (*y + dh > height) *y = height - dh;
	if (*x < 0) *x = 0;
	if (*y < 0) *y = 0;
}

// Object pool types.

ObjectClass::ObjectClass(void)
	: Next(0), Coord(0), RTTIKind(RTTI_NONE), SelectedByPlayer(false),
	  ActionResult(ACTION_NONE), CNC_ID(0)
{
}

int ObjectClass::What_Am_I(void)
{
	return RTTIKind;
}

bool ObjectClass::Is_Techno(void)
{
	return RTTIKind == RTTI_INFANTRY || RTTIKind == RTTI_UNIT ||
		RTTIKind == RTTI_VESSEL || RTTIKind == RTTI_AIRCRAFT;
}

bool ObjectClass::Is_Selected_By_Player(void)
{
	return SelectedByPlayer;
}

ActionType ObjectClass::What_Action(ObjectClass * object)
{
	(void)object;
	return ActionResult;
}

ActionType ObjectClass::What_Action(CELL cell)
{
	(void)cell;
	return ActionResult;
}

TerrainClass::TerrainClass(void) : SortY(0), IconId(-1)
{
}

int TerrainClass::Sort_Y(void)
{
	return SortY;
}

static unsigned char CNC_Icons[8][256];
static unsigned char CNC_TileIcons[4][256 * 576];

static unsigned char * CNC_IconPtr(int id)
{
	if (id < 0 || id >= 8) return 0;
	return CNC_Icons[id];
}

unsigned char * TerrainClass::Radar_Icon(CELL cell)
{
	(void)cell;
	return CNC_IconPtr(IconId);
}

TechnoClass::TechnoClass(void) : VisibleOnRadar(false), Cloak(UNCLOAKED), House(0)
{
}

bool TechnoClass::Is_Visible_On_Radar(void)
{
	return VisibleOnRadar;
}

InfantryClass::InfantryClass(void) : Type(INFANTRY_NONE), House(0)
{
}

bool InfantryClass::operator==(InfantryType type)
{
	return Type == type;
}

CellClass::CellClass(void)
	: IsMapped(false), IsPlot(false), IsRadarCursor(false), IsVisible(false), Jammed(0),
	  Overlay(OVERLAY_NONE), OverlayData(0), TType(TEMPLATE_NONE), TIcon(0),
	  ClearIconVal(0), ColorTrue(0), ColorFalse(0), Occupier(0)
{
	int i;
	for (i = 0; i < 10; i++) Overlapper[i] = 0;
}

bool CellClass::Is_Visible(HouseClass * house)
{
	(void)house;
	return IsVisible;
}

int CellClass::Cell_Color(bool light)
{
	return light ? ColorTrue : ColorFalse;
}

int CellClass::Clear_Icon(void)
{
	return ClearIconVal;
}

ObjectClass * CellClass::Cell_Occupier(void)
{
	return Occupier;
}

void CellClass::Redraw_Objects(void)
{
	CNC_Rec(EV_CellRedrawObjects, 0, 0, 0, 0, 0);
}

static void CNC_EnsureCells(DisplayClass * display)
{
	if (!display->Cells) {
		display->Cells = new CellClass[MAP_CELL_TOTAL];
	}
}

DisplayClass::DisplayClass(void)
	: MapCellX(0), MapCellY(0), MapCellWidth(0), MapCellHeight(0),
	  TacticalCoord(0), DesiredTacticalCoord(0), TacLeptonWidth(0),
	  TacLeptonHeight(0), TacPixelX(0), TacPixelY(0), IsToRedraw(0),
	  IsToUpdate(0), Cells(0)
{
}

DisplayClass::DisplayClass(NoInitClass const & x)
{
	(void)x;
}

CellClass & DisplayClass::operator[](CELL cell)
{
	CNC_EnsureCells(this);
	if (cell < 0 || cell >= MAP_CELL_TOTAL) return Cells[0];
	return Cells[cell];
}

bool DisplayClass::In_Radar(CELL cell) const
{
	if ((unsigned)cell > MAP_CELL_TOTAL) return false;
	if ((unsigned)(Cell_X(cell) - MapCellX) >= (unsigned)MapCellWidth) return false;
	if ((unsigned)(Cell_Y(cell) - MapCellY) >= (unsigned)MapCellHeight) return false;
	return true;
}

ObjectClass * DisplayClass::Cell_Object(CELL cell, int & x, int & y)
{
	CNC_Rec(EV_CellObject, cell, x, y, 0, 0);
	return CNC_ScriptedCellObject;
}

void DisplayClass::One_Time(void)
{
	CNC_Rec(EV_DisplayOneTime, 0, 0, 0, 0, 0);
}

void DisplayClass::Init_Clear(void)
{
	CNC_Rec(EV_DisplayInitClear, 0, 0, 0, 0, 0);
}

void DisplayClass::Draw_It(bool forced)
{
	CNC_Rec(EV_DisplayDrawIt, forced ? 1 : 0, 0, 0, 0, 0);
}

bool DisplayClass::Map_Cell(CELL cell, HouseClass * house, bool and_for_allies)
{
	return Map_Cell(cell, house, true, and_for_allies);
}

bool DisplayClass::Map_Cell(CELL cell, HouseClass * house, bool check_radar_spied, bool and_for_allies)
{
	CNC_Rec(EV_DisplayMapCell, cell, house ? house->Class->House : -1,
		check_radar_spied ? 1 : 0, and_for_allies ? 1 : 0, 0);
	return CNC_DisplayMapResult != 0;
}

CELL DisplayClass::Click_Cell_Calc(int x, int y) const
{
	// The shipped `DISPLAY.CPP` body over the stub state.
	x -= TacPixelX;
	x = Pixel_To_Lepton(x);
	y -= TacPixelY;
	y = Pixel_To_Lepton(y);
	if ((unsigned)x < (unsigned)TacLeptonWidth &&
		(unsigned)y < (unsigned)TacLeptonHeight) {
		COORDINATE tcoord = XY_Coord(
			Pixel_To_Lepton(Lepton_To_Pixel((int)(TacticalCoord & 0xFFFF))),
			Pixel_To_Lepton(Lepton_To_Pixel((int)((TacticalCoord >> 16) & 0xFFFF))));
		return Coord_Cell(Coord_Add(tcoord, XY_Coord(x, y)));
	}
	return -1;
}

void DisplayClass::AI(KeyNumType & input, int x, int y)
{
	CNC_Rec(EV_DisplayAI, input, x, y, 0, 0);
}

void DisplayClass::Refresh_Cells(CELL cell, short const * list)
{
	CNC_Rec(EV_DisplayRefreshCells, cell, list ? list[0] : 0, 0, 0, 0);
}

void DisplayClass::Set_Map_Dimensions(int x, int y, int w, int h)
{
	CNC_Rec(EV_DisplaySetMapDims, x, y, w, h, 0);
	MapCellX = x;
	MapCellY = y;
	MapCellWidth = w;
	MapCellHeight = h;
}

void DisplayClass::Set_Tactical_Position(COORDINATE coord)
{
	CNC_Rec(EV_DisplaySetTacPos, (int)coord, 0, 0, 0, 0);
	TacticalCoord = coord;
}

void DisplayClass::Flag_Cell(CELL cell)
{
	CNC_Rec(EV_DisplayFlagCell, cell, 0, 0, 0, 0);
}

void DisplayClass::Flag_To_Redraw(bool complete)
{
	CNC_Rec(EV_FlagToRedraw, complete ? 1 : 0, 0, 0, 0, 0);
	IsToUpdate = 1;
	if (complete) IsToRedraw = 1;
}

void DisplayClass::Shroud_Cell(CELL cell, HouseClass * house)
{
	CNC_Rec(EV_ShroudCell, cell, house ? house->Class->House : -1, 0, 0, 0);
}

GadgetClass::GadgetClass(void)
	: X(0), Y(0), Width(0), Height(0), Flags(0), CNC_ID(0)
{
}

GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, bool sticky)
	: X(x), Y(y), Width(w), Height(h), Flags(flags), CNC_ID(0)
{
	(void)sticky;
}

int GadgetClass::Action(unsigned flags, KeyNumType & key)
{
	CNC_Rec(EV_GadgetAction, CNC_ID, (int)flags, key, 0, 0);
	return 0;
}

int GadgetClass::Draw_Me(int forced)
{
	CNC_Rec(EV_GadgetDrawMe, CNC_ID, forced, 0, 0, 0);
	return 0;
}

void GadgetClass::Disable(void)
{
	CNC_Rec(EV_GadgetDisable, CNC_ID, 0, 0, 0, 0);
}

void GadgetClass::Enable(void)
{
	CNC_Rec(EV_GadgetEnable, CNC_ID, 0, 0, 0, 0);
}

HouseTypeClass::HouseTypeClass(void) : House(HOUSE_NONE), BrightColor(0)
{
}

HouseClass::HouseClass(void)
	: Class(0), ActLike(HOUSE_NONE), IsActive(false), IsHuman(false),
	  IsDefeated(false), IsGPSActive(false), RadarSpied(0), RemapColor(0),
	  CurBuildings(0), CurUnits(0), CurInfantry(0), AllyMask(0)
{
	int i;
	IniName[0] = 0;
	for (i = 0; i < HOUSE_COUNT; i++) {
		UnitsKilled[i] = 0;
		BuildingsKilled[i] = 0;
	}
}

static HouseClass CNC_Houses[HOUSE_COUNT];
static HouseTypeClass CNC_HouseTypes[HOUSE_COUNT];

bool HouseClass::Is_Ally(HouseClass * other)
{
	if (!other || !other->Class) return false;
	return (AllyMask & (1 << (int)other->Class->House)) != 0;
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	if (house < 0 || house >= HOUSE_COUNT) return 0;
	return &CNC_Houses[house];
}

HouseClass * PlayerPtr = &CNC_Houses[0];

SessionPlayerList::SessionPlayerList(void) : Num(0)
{
	int i;
	for (i = 0; i < 16; i++) Items[i] = 0;
}

int SessionPlayerList::Count(void)
{
	return Num;
}

SessionPlayerEntry * SessionPlayerList::operator[](int index)
{
	if (index < 0 || index >= Num) return 0;
	return Items[index];
}

SessionClass::SessionClass(void) : Type(GAME_NORMAL), MaxPlayers(0)
{
}

SessionClass Session;

HouseListClass::HouseListClass(void) : Num(0)
{
	int i;
	for (i = 0; i < 16; i++) Items[i] = 0;
}

int HouseListClass::Count(void)
{
	return Num;
}

HouseClass * HouseListClass::Ptr(int index)
{
	if (index < 0 || index >= Num) return 0;
	return Items[index];
}

HouseListClass Houses;

SelectedListClass::SelectedListClass(void) : Num(0)
{
	int i;
	for (i = 0; i < 8; i++) Items[i] = 0;
}

int SelectedListClass::Count(void)
{
	return Num;
}

ObjectClass * SelectedListClass::operator[](int index)
{
	if (index < 0 || index >= Num) return 0;
	return Items[index];
}

SelectedListClass CurrentObject;

GadgetClass SidebarClass::Zoom;

RemapControlType ColorRemaps[16];
RemapControlType GreyScheme;

static int CNC_RemapIndex(RemapControlType * color)
{
	int i;
	if (!color) return -1;
	if (color == &GreyScheme) return 900;
	for (i = 0; i < 16; i++) {
		if (color == &ColorRemaps[i]) return i;
	}
	return -1;
}

void Fancy_Text_Print(char const * text, int x, int y, RemapControlType * color, int fore, int style)
{
	CNC_Rec(EV_FancyText, CNC_Hash(text), x, y, CNC_RemapIndex(color),
		fore + style * 1000);
}

void Fancy_Text_Print(int text, int x, int y, RemapControlType * color, int fore, int style)
{
	CNC_Rec(EV_FancyTextId, text, x, y, CNC_RemapIndex(color),
		fore + style * 1000);
}

void Fancy_Text_Print(int text, int x, int y, int fore, int back, int style)
{
	CNC_Rec(EV_FancyTextId, text, x, y, fore, back + style * 1000);
}

void Fancy_Text_Print(char const * text, int x, int y, int fore, int back, int style)
{
	CNC_Rec(EV_FancyText, CNC_Hash(text), x, y, fore, back + style * 1000);
}

void Fat_Put_Pixel(int x, int y, int color, int size, GraphicViewPortClass & page)
{
	CNC_Rec(EV_FatPixel, x, y, color, size, 0);
	if (page.Pixels) {
		for (int dy = 0; dy < size; dy++) {
			for (int dx = 0; dx < size; dx++) {
				int px = x + dx;
				int py = y + dy;
				if (px >= 0 && py >= 0 && px < page.Width && py < page.Height) {
					page.Pixels[py * page.Width + px] = (unsigned char)color;
				}
			}
		}
	}
}

OverlayTypeClass::OverlayTypeClass(void)
	: IsRadarVisible(false), IsTiberium(false), IconId(-1)
{
}

static OverlayTypeClass CNC_Overlays[32];

OverlayTypeClass & OverlayTypeClass::As_Reference(OverlayType overlay)
{
	int index = (overlay >= 0 && overlay < 32) ? (int)overlay : 31;
	return CNC_Overlays[index];
}

unsigned char * OverlayTypeClass::Radar_Icon(int data) const
{
	(void)data;
	return CNC_IconPtr(IconId);
}

static IconsetClass CNC_Iconsets[8];

unsigned char const * IconsetClass::Icon_Data(void) const
{
	return IconBuf;
}

unsigned char const * IconsetClass::Map_Data(void) const
{
	return MapTable;
}

TemplateTypeClass::TemplateTypeClass(void) : IconId(-1)
{
}

static TemplateTypeClass CNC_Templates[256];

TemplateTypeClass & TemplateTypeClass::As_Reference(int ttype)
{
	return CNC_Templates[ttype & 0xFF];
}

void const * TemplateTypeClass::Get_Image_Data(void)
{
	if (IconId < 0) return 0;
	return &CNC_Iconsets[IconId & 7];
}

void MapClass::CNC_Set_Special_Frame(int frame)
{
	SpecialRadarFrame = frame;
}

MapClass::MapClass(void) : IsSidebarActive(false)
{
	Repair.CNC_ID = 1;
	Upgrade.CNC_ID = 2;
	Zoom.CNC_ID = 3;
}

MapClass Map;

void MapClass::Help_Text(int text)
{
	CNC_Rec(EV_HelpText, text, 0, 0, 0, 0);
}

void MapClass::Override_Mouse_Shape(int shape)
{
	CNC_Rec(EV_MouseOverride, shape, 0, 0, 0, 0);
}

void MapClass::Override_Mouse_Shape(int shape, bool always)
{
	CNC_Rec(EV_MouseOverride, shape, always ? 1 : 0, 0, 0, 0);
}

void MapClass::Mouse_Right_Press(void)
{
	CNC_Rec(EV_MouseRightPress, 0, 0, 0, 0, 0);
}

void MapClass::Mouse_Left_Up(bool shadow, ObjectClass * object, int action, bool radar)
{
	CNC_Rec(EV_MouseLeftUp, -1, shadow ? 1 : 0,
		object ? object->CNC_ID : -1, action, radar ? 1 : 0);
}

void MapClass::Mouse_Left_Up(int cell, bool shadow, ObjectClass * object, int action, bool radar)
{
	CNC_Rec(EV_MouseLeftUp, cell, shadow ? 1 : 0,
		object ? object->CNC_ID : -1, action, radar ? 1 : 0);
}

void MapClass::Mouse_Left_Release(int cell, int cellx, int celly, ObjectClass * object, int action, bool radar)
{
	CNC_Rec(EV_MouseLeftRelease, cell, cellx, celly,
		object ? object->CNC_ID : -1, action + (radar ? 1000 : 0));
}

void MapClass::Set_Default_Mouse(int shape, bool zoomed)
{
	CNC_Rec(EV_SetDefaultMouse, shape, zoomed ? 1 : 0, 0, 0, 0);
}

// Object pools and the scripted environment.

static TerrainClass CNC_Terrains[16];
static InfantryClass CNC_InfantryPool[16];
static TechnoClass CNC_Technos[16];
static ObjectClass CNC_Objects[16];
static int CNC_TerrainCount = 0;
static int CNC_InfantryCount = 0;
static int CNC_TechnoCount = 0;
static int CNC_ObjectCount = 0;
static SessionPlayerEntry CNC_SessionEntries[16];

static void CNC_FillIcons(void)
{
	int id, i;
	for (id = 0; id < 8; id++) {
		for (i = 0; i < 256; i++) {
			CNC_Icons[id][i] = (unsigned char)((id * 37 + i * 3 + 1) & 0xFF);
		}
	}
	for (id = 0; id < 4; id++) {
		for (i = 0; i < 256 * 576; i++) {
			CNC_TileIcons[id][i] = (unsigned char)((id * 13 + i) & 0xFF);
		}
	}
}

extern "C" {

const CNC_Radar_Record *CNC_Radar_Record_Get(void)
{
	return &CNC_Record;
}

void CNC_Radar_Record_Reset(void)
{
	// Log-only reset: clears the record and rewires the statics the
	// shipped constructors would. Configuration (map dims, pools,
	// session) persists until a case overwrites it; case isolation
	// comes from the harness placement-new (C++) / full init (Rust).
	int i;
	memset(&CNC_Record, 0, sizeof(CNC_Record));
	for (i = 0; i < HOUSE_COUNT; i++) {
		CNC_HouseTypes[i].House = (HousesType)i;
		CNC_Houses[i].Class = &CNC_HouseTypes[i];
	}
	PlayerPtr = &CNC_Houses[0];
	LogicPage = &HidPage;
	SidebarClass::Zoom.CNC_ID = 4;
	SeenBuff.CNC_ID = 0;
	HidPage.CNC_ID = 1;
	CNC_NextBufferId = 2;
	CNC_FillIcons();
}

void CNC_Radar_Set_Seen_Width(int width)
{
	SeenBuff.Width = width;
	CNC_Ensure(&SeenBuff);
}

void CNC_Radar_Set_Map_Dims(int x, int y, int w, int h)
{
	Map.MapCellX = x;
	Map.MapCellY = y;
	Map.MapCellWidth = w;
	Map.MapCellHeight = h;
}

void CNC_Radar_Set_Tac_Leptons(int w, int h)
{
	Map.TacLeptonWidth = w;
	Map.TacLeptonHeight = h;
}

void CNC_Radar_Set_Tac_Pixel(int x, int y)
{
	Map.TacPixelX = x;
	Map.TacPixelY = y;
}

void CNC_Radar_Set_Tactical_Cell(int cell)
{
	Map.TacticalCoord = Cell_Coord(cell);
}

void CNC_Radar_Set_Desired_Cell(int cell)
{
	Map.DesiredTacticalCoord = Cell_Coord(cell);
}

void CNC_Radar_Set_Sidebar_Active(int active)
{
	Map.IsSidebarActive = active != 0;
}

void CNC_Radar_Set_Debug_Unshroud(int value)
{
	Debug_Unshroud = value != 0;
}

void CNC_Radar_Set_Display_Map_Result(int value)
{
	CNC_DisplayMapResult = value;
}

void CNC_Radar_Set_Mouse(int x, int y)
{
	CNC_MouseX = x;
	CNC_MouseY = y;
}

void CNC_Radar_Set_Mouse_Q(int x, int y)
{
	Keyboard->MouseQX = x;
	Keyboard->MouseQY = y;
}

void CNC_Radar_Set_Logic_Pos(int x, int y)
{
	CNC_LogicXPos = x;
	CNC_LogicYPos = y;
	HidPage.XPos = x;
	HidPage.YPos = y;
}

void CNC_Radar_Set_Session_Type(int type)
{
	Session.Type = (GameType)type;
}

void CNC_Radar_Set_Max_Players(int count)
{
	Session.MaxPlayers = count;
}

void CNC_Radar_Add_Session_Player(int house)
{
	int index = Session.Players.Num;
	if (index < 16) {
		CNC_SessionEntries[index].Player.ID = house;
		Session.Players.Items[index] = &CNC_SessionEntries[index];
		Session.Players.Num++;
	}
}

void CNC_Radar_Add_House_List(int house)
{
	int index = Houses.Num;
	if (index < 16 && house >= 0 && house < HOUSE_COUNT) {
		Houses.Items[index] = &CNC_Houses[house];
		Houses.Num++;
	}
}

void CNC_Radar_Set_Player(int house)
{
	if (house >= 0 && house < HOUSE_COUNT) {
		PlayerPtr = &CNC_Houses[house];
		CNC_Houses[house].ActLike = (HousesType)house;
	}
}

void CNC_Radar_Set_House_Active(int house, int value)
{
	if (house >= 0 && house < HOUSE_COUNT) CNC_Houses[house].IsActive = value != 0;
}

void CNC_Radar_Set_House_Spied(int house, int mask)
{
	if (house >= 0 && house < HOUSE_COUNT) CNC_Houses[house].RadarSpied = mask;
}

void CNC_Radar_Set_House_Name(int house, char const * name)
{
	if (house >= 0 && house < HOUSE_COUNT && name) {
		strncpy(CNC_Houses[house].IniName, name, 31);
		CNC_Houses[house].IniName[31] = 0;
	}
}

void CNC_Radar_Set_House_Counts(int house, int buildings, int units, int infantry)
{
	if (house >= 0 && house < HOUSE_COUNT) {
		CNC_Houses[house].CurBuildings = buildings;
		CNC_Houses[house].CurUnits = units;
		CNC_Houses[house].CurInfantry = infantry;
	}
}

void CNC_Radar_Set_House_Kills(int house, int other, int units, int buildings)
{
	if (house >= 0 && house < HOUSE_COUNT && other >= 0 && other < HOUSE_COUNT) {
		CNC_Houses[house].UnitsKilled[other] = units;
		CNC_Houses[house].BuildingsKilled[other] = buildings;
	}
}

void CNC_Radar_Set_House_Flags(int house, int human, int defeated, int gps)
{
	if (house >= 0 && house < HOUSE_COUNT) {
		CNC_Houses[house].IsHuman = human != 0;
		CNC_Houses[house].IsDefeated = defeated != 0;
		CNC_Houses[house].IsGPSActive = gps != 0;
	}
}

void CNC_Radar_Set_House_Ally_Mask(int house, int mask)
{
	if (house >= 0 && house < HOUSE_COUNT) CNC_Houses[house].AllyMask = mask;
}

void CNC_Radar_Set_Remap_Bar(int index, int value)
{
	if (index >= 0 && index < 16) ColorRemaps[index].Bar = value;
}

void CNC_Radar_Set_Cell_Color(int cell, int true_color, int false_color)
{
	Map[cell].ColorTrue = true_color;
	Map[cell].ColorFalse = false_color;
}

void CNC_Radar_Set_Cell_Mapped(int cell, int value)
{
	Map[cell].IsMapped = value != 0;
}

void CNC_Radar_Set_Cell_Jammed(int cell, int mask)
{
	Map[cell].Jammed = mask;
}

void CNC_Radar_Set_Cell_Overlay(int cell, int overlay, int data)
{
	Map[cell].Overlay = (OverlayType)overlay;
	Map[cell].OverlayData = data;
}

void CNC_Radar_Set_Cell_TType(int cell, int ttype, int icon)
{
	Map[cell].TType = ttype;
	Map[cell].TIcon = icon;
}

void CNC_Radar_Set_Cell_Clear_Icon(int cell, int icon)
{
	Map[cell].ClearIconVal = icon;
}

void CNC_Radar_Set_Occupier(int cell, void * object)
{
	Map[cell].Occupier = (ObjectClass *)object;
}

void CNC_Radar_Set_Overlapper(int cell, int slot, void * object)
{
	if (slot >= 0 && slot < 10) Map[cell].Overlapper[slot] = (ObjectClass *)object;
}

void CNC_Radar_Set_Cell_Object(void * object)
{
	CNC_ScriptedCellObject = (ObjectClass *)object;
}

void *CNC_Radar_Make_Terrain(int sort_y, int icon_id)
{
	int index = CNC_TerrainCount;
	TerrainClass * object;
	if (index >= 16) return 0;
	object = &CNC_Terrains[index];
	object->SortY = sort_y;
	object->IconId = icon_id;
	object->RTTIKind = RTTI_TERRAIN;
	object->CNC_ID = 100 + index;
	CNC_TerrainCount++;
	return object;
}

void *CNC_Radar_Make_Infantry(int type, int house, int coord, int visible)
{
	int index = CNC_InfantryCount;
	InfantryClass * object;
	if (index >= 16) return 0;
	object = &CNC_InfantryPool[index];
	object->Type = (InfantryType)type;
	object->House = (house >= 0 && house < HOUSE_COUNT) ? &CNC_Houses[house] : 0;
	object->Coord = (COORDINATE)coord;
	object->VisibleOnRadar = visible != 0;
	object->RTTIKind = RTTI_INFANTRY;
	object->CNC_ID = 200 + index;
	CNC_InfantryCount++;
	return object;
}

void *CNC_Radar_Make_Techno(int rtti, int coord, int visible, int selected)
{
	int index = CNC_TechnoCount;
	TechnoClass * object;
	if (index >= 16) return 0;
	object = &CNC_Technos[index];
	object->Coord = (COORDINATE)coord;
	object->VisibleOnRadar = visible != 0;
	object->SelectedByPlayer = selected != 0;
	object->RTTIKind = rtti;
	object->CNC_ID = 300 + index;
	CNC_TechnoCount++;
	return object;
}

void CNC_Radar_Set_Next(void * object, void * next)
{
	if (object) ((ObjectClass *)object)->Next = (ObjectClass *)next;
}

void CNC_Radar_Set_Object_Action(void * object, int action)
{
	if (object) ((ObjectClass *)object)->ActionResult = (ActionType)action;
}

void CNC_Radar_Set_Current_Object(void * object)
{
	if (object) {
		CurrentObject.Items[0] = (ObjectClass *)object;
		CurrentObject.Num = 1;
	} else {
		CurrentObject.Num = 0;
	}
}

void CNC_Radar_Set_Overlay_Icon(int overlay, int icon_id)
{
	OverlayTypeClass::As_Reference((OverlayType)overlay).IconId = icon_id;
}

void CNC_Radar_Set_Overlay_Flags(int overlay, int visible, int tiberium)
{
	OverlayTypeClass * entry = &OverlayTypeClass::As_Reference((OverlayType)overlay);
	entry->IsRadarVisible = visible != 0;
	entry->IsTiberium = tiberium != 0;
}

void CNC_Radar_Set_Template_Iconset(int ttype, int icon_id)
{
	CNC_Templates[ttype & 0xFF].IconId = icon_id;
	if (icon_id >= 0) {
		CNC_Iconsets[icon_id & 7].IconBuf = CNC_TileIcons[icon_id & 7];
	}
}

void CNC_Radar_Set_Template_Map(int ttype, int icon, int value)
{
	int icon_id = CNC_Templates[ttype & 0xFF].IconId;
	if (icon_id < 0) icon_id = 0;
	CNC_Iconsets[icon_id & 7].MapTable[icon & 0xFF] = (unsigned char)value;
}

void CNC_Radar_Clear_Logic(void)
{
	CNC_Ensure(&HidPage);
	memset(HidPage.Pixels, 0, HidPage.Width * HidPage.Height);
	CNC_Ensure(&SeenBuff);
	memset(SeenBuff.Pixels, 0, SeenBuff.Width * SeenBuff.Height);
}

int CNC_Radar_Logic_Pixel(int x, int y)
{
	return HidPage.Get_Pixel(x, y);
}

int CNC_Radar_Cell_Jammed(int cell)
{
	return Map[cell].Jammed;
}

int CNC_Radar_Cell_Is_Plot(int cell)
{
	return Map[cell].IsPlot ? 1 : 0;
}

int CNC_Radar_Cell_Is_Cursor(int cell)
{
	return Map[cell].IsRadarCursor ? 1 : 0;
}

int CNC_Radar_Cell_Is_Mapped(int cell)
{
	return Map[cell].IsMapped ? 1 : 0;
}

void CNC_Radar_Set_House_Remap(int house, int index)
{
	if (house >= 0 && house < HOUSE_COUNT) CNC_Houses[house].RemapColor = index;
}

}

/* ---- TD additions ---- */
GameType GameToPlay = GAME_NORMAL;
int map_c_width = 0;
int map_c_height = 0;
int CNC_Radar_ResolutionFactor = 0;
int CNC_Radar_TabHeight = 0;
UnitClass::UnitClass(void)
{
}
void CNC_Radar_Set_Resolution_Factor(int value) { CNC_Radar_ResolutionFactor = value; }
void CNC_Radar_Set_Tab_Height(int value) { CNC_Radar_TabHeight = value; }
int MapClass::Get_Tab_Height(void) { return CNC_Radar_TabHeight; }

/* ---- TD additions ---- */
int MPlayerMax = 0;
int MPlayerTColors[16] = {0};
void CNC_Radar_Set_MPlayer_Max(int value) { MPlayerMax = value; }
void CNC_Radar_Set_MPlayer_TColor(int index, int value)
{
	if (index >= 0 && index < 16) MPlayerTColors[index] = value;
}

/* ---- TD additions: multiplayer identity ---- */
int MPlayerCount = 0;
unsigned char MPlayerID[16] = {0};
char MPlayerNames[16][12] = {{0}};
unsigned char Build_MPlayerID(int color, HousesType house)
{
	return (unsigned char)((color << 4) + (int)house);
}
void CNC_Radar_Set_MPlayer_Count(int value) { MPlayerCount = value; }
void CNC_Radar_Set_MPlayer_ID(int index, int value)
{
	if (index >= 0 && index < 16) MPlayerID[index] = (unsigned char)value;
}
void CNC_Radar_Set_MPlayer_Name(int index, char const * name)
{
	if (index < 0 || index >= 16) return;
	int i = 0;
	if (name) {
		for (; name[i] && i < 11; i++) MPlayerNames[index][i] = name[i];
	}
	MPlayerNames[index][i] = 0;
}

void CNC_Radar_Set_Cell_Visible(int cell, int value)
{
	if (cell >= 0 && cell < MAP_CELL_TOTAL) Map[cell].IsVisible = value != 0;
}

RadarClass::TacticalClass &RadarClass::CNC_Button(void)
{
	return RadarButton;
}
