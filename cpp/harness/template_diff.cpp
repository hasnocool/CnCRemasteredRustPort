// Differential harness for the Red Alert `TemplateClass`.
//
// The C++ side is the shipped `REDALERT/TEMPLATE.CPP` over the closure stub
// (`cpp/extracted/template/templatestub.h`): the flattened `ObjectClass`,
// `CellClass` and `MapClass`, the concrete template pool, and the icon-map
// read. The Rust side is `rust/cnc_template`. Both are driven with the same
// world reset, the same template types, the same icon maps and the same cells,
// and every resulting object field, pool count, cell field and map counter is
// checked against both sides.
//
// The shipped facts the cases pin, read off the vendor source:
//
//   * the constructor chains `ObjectClass(RTTI_TEMPLATE, Templates.ID(this))`,
//     so a fresh slot is RTTI 22 with its ID equal to the pool slot index
//     (`DEFINES.H:444`, `ABSTRACT.H:89`);
//   * `Mark` walks `Coord_Cell(Coord) + y*MAP_CELL_W + x` over
//     `Class->Width` by `Class->Height`; the map is 128 wide
//     (`DEFINES.H:514-516`, `TEMPLATE.CPP:90-150`);
//   * a real icon is a map byte that is not `-1`; a clear template writes
//     `TEMPLATE_NONE`/0, and a real mark-down clears `Smudge`/`Overlay` to
//     their -1 sentinels (`DEFINES.H:1523,2217`, `TEMPLATE.CPP:118-140`);
//   * `MARK_UP` clears only `TType == Class->Type && TIcon == number`;
//   * a mark-down ends with `delete this`, whose destructor runs `Limbo()`
//     when `GameActive` and then frees the slot; `Limbo` re-runs `Mark(UP)`
//     with the shipped `noup` set, so the cells are visited twice;
//   * `Init` is `Templates.Free_All()` (`TEMPLATE.CPP:61-63`);
//   * the pool allocates the first false flag, zeroes the slot and sets
//     `IsActive`; delete clears it and frees the slot (`HEAP.CPP:222-267`).

#define private public
#include "template.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_template_pool_init(int count);
void cnc_template_init(void);
void *cnc_template_new(uint16_t template_type, int pos);
void cnc_template_delete(void *object);
int cnc_template_mark(void *object, uint8_t mark);
void cnc_template_prepare_placed(void *object, uint32_t coord);
void cnc_template_world_reset(int game_active, int scenario_init, int theater);
void cnc_template_type_set(int slot, uint16_t template_type, int width,
                           int height, const void *image_data);
void cnc_template_map_set_dims(int x, int y, int w, int h);
void cnc_template_map_cell_set(int cell, uint16_t ttype, int ticon, int overlay,
                               int overlay_data, int smudge, int smudge_data);
uint16_t cnc_template_cell_ttype(int cell);
int cnc_template_cell_ticon(int cell);
int cnc_template_cell_overlay(int cell);
int cnc_template_cell_overlay_data(int cell);
int cnc_template_cell_smudge(int cell);
int cnc_template_cell_smudge_data(int cell);
int cnc_template_cell_land(int cell);
int cnc_template_cell_redraw_count(int cell);
int cnc_template_cell_recalc_count(int cell);
int cnc_template_cell_flagged(int cell);
int cnc_template_map_flag_to_redraw(void);
int cnc_template_map_submit_count(void);
int cnc_template_map_remove_count(void);
int cnc_template_pool_active(void);
int cnc_template_pool_id(const void *object);
int cnc_template_rtti(const void *object);
int cnc_template_id(const void *object);
uint32_t cnc_template_coord(const void *object);
int cnc_template_height(const void *object);
int cnc_template_is_active(const void *object);
int cnc_template_is_down(const void *object);
int cnc_template_is_in_limbo(const void *object);
int cnc_template_is_to_display(const void *object);
int cnc_template_is_selected(const void *object);
int cnc_template_selected_mask(const void *object);
int cnc_template_class_type(const void *object);
int cnc_template_class_width(const void *object);
int cnc_template_class_height(const void *object);
const void *cnc_template_class_image(const void *object);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL [case %d] %s: expected %d, got %d\n",
		            case_index, what, expected, actual);
	}
}

void check_both(int expected, int cpp_value, int rust_value, const char *what)
{
	check_eq(expected, cpp_value, what);
	check_eq(expected, rust_value, what);
}

/* The shipped icon set shape the closure reads: the first dword is the map's
** offset from the icon-set base (`WIN32LIB/ICONSET.CPP:334-341`). */
struct IconSet {
	int Map;
	signed char Data[16];
};

alignas(TemplateClass) unsigned char Pool[sizeof(TemplateClass) * 256];

struct ObjectSnapshot {
	int rtti;
	int id;
	int coord;
	int height;
	int active;
	int down;
	int in_limbo;
	int to_display;
	int selected;
	int selected_mask;
	int class_type;
	int class_width;
	int class_height;
	int pool_id;
	int pool_active;
};

struct CellSnapshot {
	int ttype;
	int ticon;
	int overlay;
	int overlay_data;
	int smudge;
	int smudge_data;
	int land;
	int redraw;
	int recalc;
	int flagged;
};

ObjectSnapshot cpp_snapshot(const TemplateClass *object)
{
	ObjectSnapshot snap;
	snap.rtti = (int)object->RTTI;
	snap.id = object->ID;
	snap.coord = (int)object->Coord;
	snap.height = object->Height;
	snap.active = (int)object->IsActive;
	snap.down = (int)object->IsDown;
	snap.in_limbo = (int)object->IsInLimbo;
	snap.to_display = (int)object->IsToDisplay;
	snap.selected = (int)object->IsSelected;
	snap.selected_mask = (int)object->IsSelectedMask;
	snap.class_type = object->Class ? (int)object->Class->Type : -99;
	snap.class_width = object->Class ? (int)object->Class->Width : -99;
	snap.class_height = object->Class ? (int)object->Class->Height : -99;
	snap.pool_id = Templates.ID(object);
	snap.pool_active = Templates.Active_Count();
	return snap;
}

ObjectSnapshot rust_snapshot(const void *object)
{
	ObjectSnapshot snap;
	snap.rtti = cnc_template_rtti(object);
	snap.id = cnc_template_id(object);
	snap.coord = (int)cnc_template_coord(object);
	snap.height = cnc_template_height(object);
	snap.active = cnc_template_is_active(object);
	snap.down = cnc_template_is_down(object);
	snap.in_limbo = cnc_template_is_in_limbo(object);
	snap.to_display = cnc_template_is_to_display(object);
	snap.selected = cnc_template_is_selected(object);
	snap.selected_mask = cnc_template_selected_mask(object);
	snap.class_type = cnc_template_class_type(object);
	snap.class_width = cnc_template_class_width(object);
	snap.class_height = cnc_template_class_height(object);
	snap.pool_id = cnc_template_pool_id(object);
	snap.pool_active = cnc_template_pool_active();
	return snap;
}

void check_snapshot(const ObjectSnapshot &expected, const ObjectSnapshot &cpp,
                    const ObjectSnapshot &rust, const char *what)
{
	check_both(expected.rtti, cpp.rtti, rust.rtti, what);
	check_both(expected.id, cpp.id, rust.id, what);
	check_both(expected.coord, cpp.coord, rust.coord, what);
	check_both(expected.height, cpp.height, rust.height, what);
	check_both(expected.active, cpp.active, rust.active, what);
	check_both(expected.down, cpp.down, rust.down, what);
	check_both(expected.in_limbo, cpp.in_limbo, rust.in_limbo, what);
	check_both(expected.to_display, cpp.to_display, rust.to_display, what);
	check_both(expected.selected, cpp.selected, rust.selected, what);
	check_both(expected.selected_mask, cpp.selected_mask, rust.selected_mask, what);
	check_both(expected.class_type, cpp.class_type, rust.class_type, what);
	check_both(expected.class_width, cpp.class_width, rust.class_width, what);
	check_both(expected.class_height, cpp.class_height, rust.class_height, what);
	check_both(expected.pool_id, cpp.pool_id, rust.pool_id, what);
	check_both(expected.pool_active, cpp.pool_active, rust.pool_active, what);
}

CellSnapshot cpp_cell(int cell)
{
	const CellClass &value = Map[(CELL)cell];
	CellSnapshot snap;
	snap.ttype = (int)value.TType;
	snap.ticon = (int)value.TIcon;
	snap.overlay = (int)value.Overlay;
	snap.overlay_data = (int)value.OverlayData;
	snap.smudge = (int)value.Smudge;
	snap.smudge_data = (int)value.SmudgeData;
	snap.land = (int)value.Land;
	snap.redraw = value.RedrawCount;
	snap.recalc = value.RecalcCount;
	snap.flagged = (int)Map.Is_Cell_Flagged((CELL)cell);
	return snap;
}

CellSnapshot rust_cell(int cell)
{
	CellSnapshot snap;
	snap.ttype = (int)cnc_template_cell_ttype(cell);
	snap.ticon = cnc_template_cell_ticon(cell);
	snap.overlay = cnc_template_cell_overlay(cell);
	snap.overlay_data = cnc_template_cell_overlay_data(cell);
	snap.smudge = cnc_template_cell_smudge(cell);
	snap.smudge_data = cnc_template_cell_smudge_data(cell);
	snap.land = cnc_template_cell_land(cell);
	snap.redraw = cnc_template_cell_redraw_count(cell);
	snap.recalc = cnc_template_cell_recalc_count(cell);
	snap.flagged = cnc_template_cell_flagged(cell);
	return snap;
}

void check_cell(int cell, const CellSnapshot &expected, const CellSnapshot &cpp,
                const CellSnapshot &rust)
{
	char what[96];
	std::snprintf(what, sizeof(what), "cell %d TType", cell);
	check_both(expected.ttype, cpp.ttype, rust.ttype, what);
	std::snprintf(what, sizeof(what), "cell %d TIcon", cell);
	check_both(expected.ticon, cpp.ticon, rust.ticon, what);
	std::snprintf(what, sizeof(what), "cell %d Overlay", cell);
	check_both(expected.overlay, cpp.overlay, rust.overlay, what);
	std::snprintf(what, sizeof(what), "cell %d OverlayData", cell);
	check_both(expected.overlay_data, cpp.overlay_data, rust.overlay_data, what);
	std::snprintf(what, sizeof(what), "cell %d Smudge", cell);
	check_both(expected.smudge, cpp.smudge, rust.smudge, what);
	std::snprintf(what, sizeof(what), "cell %d SmudgeData", cell);
	check_both(expected.smudge_data, cpp.smudge_data, rust.smudge_data, what);
	std::snprintf(what, sizeof(what), "cell %d Land", cell);
	check_both(expected.land, cpp.land, rust.land, what);
	std::snprintf(what, sizeof(what), "cell %d redraw", cell);
	check_both(expected.redraw, cpp.redraw, rust.redraw, what);
	std::snprintf(what, sizeof(what), "cell %d recalc", cell);
	check_both(expected.recalc, cpp.recalc, rust.recalc, what);
	std::snprintf(what, sizeof(what), "cell %d flagged", cell);
	check_both(expected.flagged, cpp.flagged, rust.flagged, what);
}

void cpp_reset(int game_active, int scenario_init, int theater, int count)
{
	GameActive = game_active != 0;
	ScenarioInit = scenario_init;
	LastTheater = (TheaterType)theater;
	Templates.Set_Heap(Pool, count, (int)sizeof(TemplateClass));
	Map = MapClass();
	TemplateTypes = TemplateTypeHeapClass();
}

void rust_reset(int game_active, int scenario_init, int theater, int count)
{
	cnc_template_pool_init(count);
	cnc_template_world_reset(game_active, scenario_init, theater);
	cnc_template_map_set_dims(0, 0, 128, 128);
}

void both_reset(int game_active, int scenario_init, int theater, int count)
{
	cpp_reset(game_active, scenario_init, theater, count);
	rust_reset(game_active, scenario_init, theater, count);
}

void set_type(int slot, int type, int width, int height, const IconSet *set)
{
	TemplateTypes[slot].Type = (TemplateType)type;
	TemplateTypes[slot].Theater = 0;
	TemplateTypes[slot].Width = (unsigned char)width;
	TemplateTypes[slot].Height = (unsigned char)height;
	TemplateTypes[slot].ImageData = set;
	TemplateTypes[slot].IsSentient = false;
	TemplateTypes[slot].IsFootprint = false;
	cnc_template_type_set(slot, (uint16_t)type, width, height, set);
}

void set_cell(int cell, int type, int icon, int overlay, int overlay_data,
              int smudge, int smudge_data)
{
	Map[(CELL)cell].TType = (TemplateType)type;
	Map[(CELL)cell].TIcon = (unsigned char)icon;
	Map[(CELL)cell].Overlay = (OverlayType)overlay;
	Map[(CELL)cell].OverlayData = (unsigned char)overlay_data;
	Map[(CELL)cell].Smudge = (SmudgeType)smudge;
	Map[(CELL)cell].SmudgeData = (unsigned char)smudge_data;
	cnc_template_map_cell_set(cell, (uint16_t)type, icon, overlay, overlay_data,
	                          smudge, smudge_data);
}

void icon_set(IconSet *set, int offset, const signed char *icons, int count)
{
	std::memset(set, -1, sizeof(*set));
	set->Map = offset;
	for (int index = 0; index < count; index++) {
		set->Data[index] = icons[index];
	}
}

uint32_t xy_cell(int x, int y)
{
	return (uint32_t)((x & 0x7F) | ((y & 0x7F) << 7));
}

uint32_t cell_coord(uint32_t cell)
{
	uint32_t x = cell & 0x7F;
	uint32_t y = (cell >> 7) & 0x7F;
	return 128u | (x << 8) | (128u << 16) | (y << 24);
}

int pool_both()
{
	return Templates.Active_Count();
}

} // namespace

int main()
{
	// A. Fresh allocation and the constructor's chained identity.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {0, 1, 2, 3};
		icon_set(&set, 4, icons, 4);
		set_type(7, 7, 2, 2, &set);

		TemplateClass *cpp = new TemplateClass((TemplateType)7, -1);
		void *rust = cnc_template_new(7, -1);
		ObjectSnapshot expected = {22, 0, (int)0xFFFFFFFFu, 0, 1, 0, 1, 0, 0, 0, 7, 2, 2, 0, 1};
		check_snapshot(expected, cpp_snapshot(cpp), rust_snapshot(rust), "fresh template");
		check_both(1, pool_both(), cnc_template_pool_active(), "pool active");
		check_both(1, (int)cpp->IsActive, cnc_template_is_active(rust), "IsActive");
		check_both((int)(uint32_t)0xFFFFFFFF, (int)cpp->Coord,
		           (int)cnc_template_coord(rust), "AbstractClass Coord");

		delete cpp;
		cnc_template_delete(rust);
		check_both(0, pool_both(), cnc_template_pool_active(), "delete frees the slot");
	}

	// B. `Init` frees every slot.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		TemplateClass *a = new TemplateClass((TemplateType)1, -1);
		TemplateClass *b = new TemplateClass((TemplateType)1, -1);
		void *ra = cnc_template_new(1, -1);
		void *rb = cnc_template_new(1, -1);
		check_both(2, pool_both(), cnc_template_pool_active(), "two allocations");
		TemplateClass::Init();
		cnc_template_init();
		check_both(0, pool_both(), cnc_template_pool_active(), "Init is Free_All");
		(void)a; (void)b; (void)ra; (void)rb;
	}

	// C. Pool exhaustion answers null at the third slot of a two-slot pool.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 2);
		TemplateClass *a = new TemplateClass((TemplateType)1, -1);
		TemplateClass *b = new TemplateClass((TemplateType)1, -1);
		void *c = TemplateClass::operator new(sizeof(TemplateClass));
		void *ra = cnc_template_new(1, -1);
		void *rb = cnc_template_new(1, -1);
		void *rc = cnc_template_new(1, -1);
		check_both(0, c == NULL ? 0 : 1, rc == NULL ? 0 : 1, "third allocation is null");
		check_both(2, pool_both(), cnc_template_pool_active(), "pool stays full");
		if (c) TemplateClass::operator delete(c);
		delete a;
		delete b;
		cnc_template_delete(ra);
		cnc_template_delete(rb);
	}

	// D. A clear template writes `TEMPLATE_NONE`/0 and clears the two layers.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[1] = {9};
		icon_set(&set, 4, icons, 1);
		set_type(0, TEMPLATE_CLEAR1, 1, 1, &set);
		set_cell(0, TEMPLATE_CLEAR1, 0, 0, 0, 0, 0);

		TemplateClass *cpp = new TemplateClass(TEMPLATE_CLEAR1, (CELL)xy_cell(0, 0));
		void *rust = cnc_template_new(TEMPLATE_CLEAR1, (int)xy_cell(0, 0));
		check_both(0, pool_both(), cnc_template_pool_active(), "mark-down deleted the object");
		CellSnapshot expected = {TEMPLATE_NONE, 0, -1, 0, -1, 0, LAND_CLEAR, 2, 2, 1};
		check_cell(0, expected, cpp_cell(0), rust_cell(0));
		check_both(1, Map.FlagToRedraw, cnc_template_map_flag_to_redraw(), "Flag_To_Redraw");
		check_both(0, Map.SubmitCount, cnc_template_map_submit_count(), "no Submit after delete");
		(void)cpp; (void)rust;
	}

	// E. A 2x2 real-icon grid; the mark-down visits it twice (down, then the
	//    self-delete's Limbo mark-up with `noup` set).
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {0, 1, 2, 3};
		icon_set(&set, 4, icons, 4);
		set_type(3, 3, 2, 2, &set);
		for (int index = 0; index < 4; index++) {
			int cell = 5 + (index / 2) * 128 + (index % 2);
			set_cell(cell, 77, 66, 5, 7, 9, 11);
		}

		TemplateClass *cpp = new TemplateClass((TemplateType)3, (CELL)xy_cell(5, 0));
		void *rust = cnc_template_new(3, (int)xy_cell(5, 0));
		check_both(0, pool_both(), cnc_template_pool_active(), "grid mark-down deleted");
		for (int index = 0; index < 4; index++) {
			int cell = 5 + (index / 2) * 128 + (index % 2);
			CellSnapshot expected = {3, index, -1, 0, -1, 0, LAND_ROUGH, 2, 2, 1};
			check_cell(cell, expected, cpp_cell(cell), rust_cell(cell));
		}
		(void)cpp; (void)rust;
	}

	// F. Mark-up clears only the cells whose type and icon number match.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {0, 1, 2, 3};
		icon_set(&set, 4, icons, 4);
		set_type(2, 2, 2, 2, &set);

		TemplateClass *cpp = new TemplateClass((TemplateType)2, -1);
		void *rust = cnc_template_new(2, -1);
		cpp->Coord = cell_coord(xy_cell(5, 0));
		cpp->IsInLimbo = false;
		cpp->IsDown = true;
		cnc_template_prepare_placed(rust, cell_coord(xy_cell(5, 0)));

		for (int index = 0; index < 4; index++) {
			int cell = 5 + (index / 2) * 128 + (index % 2);
			set_cell(cell, 2, index, 5, 7, 9, 11);
		}
		set_cell(5 + 128 + 1, 9, 3, 5, 7, 9, 11);

		check_both(1, cpp->Mark(MARK_UP) ? 1 : 0, cnc_template_mark(rust, MARK_UP), "Mark(UP)");
		for (int index = 0; index < 3; index++) {
			int cell = 5 + (index / 2) * 128 + (index % 2);
			CellSnapshot expected = {TEMPLATE_NONE, 0, 5, 7, 9, 11, LAND_WALL, 1, 1, 1};
			check_cell(cell, expected, cpp_cell(cell), rust_cell(cell));
		}
		CellSnapshot survivor = {9, 3, 5, 7, 9, 11, LAND_WALL, 1, 1, 1};
		check_cell(5 + 128 + 1, survivor, cpp_cell(5 + 128 + 1), rust_cell(5 + 128 + 1));

		delete cpp;
		cnc_template_delete(rust);
		check_both(0, pool_both(), cnc_template_pool_active(), "mark-up delete");
	}

	// G. Non-real icons (`-1`) are skipped.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {0, -1, -1, 3};
		icon_set(&set, 4, icons, 4);
		set_type(4, 4, 2, 2, &set);
		for (int index = 0; index < 4; index++) {
			int cell = 10 + (index / 2) * 128 + (index % 2);
			set_cell(cell, 55, 44, 1, 2, 3, 4);
		}
		TemplateClass *cpp = new TemplateClass((TemplateType)4, (CELL)xy_cell(10, 0));
		void *rust = cnc_template_new(4, (int)xy_cell(10, 0));
		CellSnapshot real = {4, 0, -1, 0, -1, 0, LAND_ROUGH, 2, 2, 1};
		check_cell(10, real, cpp_cell(10), rust_cell(10));
		CellSnapshot skipped = {55, 44, 1, 2, 3, 4, LAND_CLEAR, 0, 0, 0};
		check_cell(10 + 1, skipped, cpp_cell(10 + 1), rust_cell(10 + 1));
		check_cell(10 + 128, skipped, cpp_cell(10 + 128), rust_cell(10 + 128));
		CellSnapshot last = {4, 3, -1, 0, -1, 0, LAND_ROUGH, 2, 2, 1};
		check_cell(10 + 128 + 1, last, cpp_cell(10 + 128 + 1), rust_cell(10 + 128 + 1));
		(void)cpp; (void)rust;
	}

	// H. Out-of-radar cells are skipped.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {0, 1, 2, 3};
		icon_set(&set, 4, icons, 4);
		set_type(5, 5, 2, 2, &set);
		Map.MapCellWidth = 2;
		Map.MapCellHeight = 2;
		cnc_template_map_set_dims(0, 0, 2, 2);
		set_cell(10, 55, 44, 1, 2, 3, 4);
		TemplateClass *cpp = new TemplateClass((TemplateType)5, (CELL)xy_cell(10, 0));
		void *rust = cnc_template_new(5, (int)xy_cell(10, 0));
		CellSnapshot untouched = {55, 44, 1, 2, 3, 4, LAND_CLEAR, 0, 0, 0};
		check_cell(10, untouched, cpp_cell(10), rust_cell(10));
		(void)cpp; (void)rust;
	}

	// I. The icon map is the first dword's offset; a 1x1 template writes the
	//    icon number 0.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[4] = {6, 7, 8, 9};
		icon_set(&set, 4, icons, 4);
		set_type(6, 6, 1, 1, &set);
		TemplateClass *cpp = new TemplateClass((TemplateType)6, (CELL)xy_cell(20, 3));
		void *rust = cnc_template_new(6, (int)xy_cell(20, 3));
		int cell = 20 + 3 * 128;
		CellSnapshot expected = {6, 0, -1, 0, -1, 0, LAND_ROUGH, 2, 2, 1};
		check_cell(cell, expected, cpp_cell(cell), rust_cell(cell));
		(void)cpp; (void)rust;
	}

	// J. `delete` on a placed object runs the destructor's Limbo mark-up.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		IconSet set;
		const signed char icons[1] = {0};
		icon_set(&set, 4, icons, 1);
		set_type(8, 8, 1, 1, &set);
		TemplateClass *cpp = new TemplateClass((TemplateType)8, -1);
		void *rust = cnc_template_new(8, -1);
		cpp->Coord = cell_coord(xy_cell(30, 4));
		cpp->IsInLimbo = false;
		cpp->IsDown = true;
		cnc_template_prepare_placed(rust, cell_coord(xy_cell(30, 4)));
		int cell = 30 + 4 * 128;
		set_cell(cell, 8, 0, 2, 3, 4, 5);

		delete cpp;
		cnc_template_delete(rust);
		check_both(0, pool_both(), cnc_template_pool_active(), "destructor frees");
		CellSnapshot expected = {TEMPLATE_NONE, 0, 2, 3, 4, 5, LAND_WALL, 1, 1, 1};
		check_cell(cell, expected, cpp_cell(cell), rust_cell(cell));
	}

	// K. The interior-theater override sees the clear template and sets rock.
	++case_index;
	{
		both_reset(1, 0, THEATER_INTERIOR, 256);
		IconSet set;
		const signed char icons[1] = {0};
		icon_set(&set, 4, icons, 1);
		set_type(0, TEMPLATE_CLEAR1, 1, 1, &set);
		TemplateClass *cpp = new TemplateClass(TEMPLATE_CLEAR1, (CELL)xy_cell(0, 0));
		void *rust = cnc_template_new(TEMPLATE_CLEAR1, (int)xy_cell(0, 0));
		CellSnapshot expected = {TEMPLATE_NONE, 0, -1, 0, -1, 0, LAND_ROCK, 2, 2, 1};
		check_cell(0, expected, cpp_cell(0), rust_cell(0));
		(void)cpp; (void)rust;
	}

	// L. A missing image pointer refuses the mark before the loop.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		set_type(11, 11, 2, 2, NULL);
		TemplateClass *cpp = new TemplateClass((TemplateType)11, -1);
		void *rust = cnc_template_new(11, -1);
		check_both(0, cpp->Mark(MARK_DOWN) ? 1 : 0,
		           cnc_template_mark(rust, MARK_DOWN), "null image refuses");
		check_both(0, (int)cpp->IsDown, cnc_template_is_down(rust), "IsDown unchanged");
		check_both(0, Map[(CELL)0].RedrawCount, cnc_template_cell_redraw_count(0),
		           "no cell visited");
		delete cpp;
		cnc_template_delete(rust);
	}

	// M. Delete of a null pointer is safe on both sides.
	++case_index;
	{
		both_reset(1, 0, THEATER_TEMPERATE, 256);
		TemplateClass::operator delete(NULL);
		cnc_template_delete(NULL);
		check_both(0, pool_both(), cnc_template_pool_active(), "null delete");
		check_eq(0, failures, "no failures so far");
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
