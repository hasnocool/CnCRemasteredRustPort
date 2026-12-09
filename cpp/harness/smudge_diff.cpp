// Differential test: `SmudgeClass` from REDALERT/SMUDGE.CPP vs the cpp2rust
// translation.
//
// A smudge is a transitory object: it exists only long enough to write its
// artwork into the map's cell data and then deletes itself. That shape is the
// unit, and it is what every section below checks:
//
//   * the constructor is `ObjectClass(RTTI_SMUDGE, Smudges.ID(this))` followed
//     by `Unlimbo(pos)`, whose virtual `Mark(MARK_DOWN)` reaches the derived
//     `Mark` -- which writes the cells and then `delete this`. The pointer the
//     constructor returns is a freed pool slot, so the observable is the map;
//   * a crater picks `SMUDGE_CRATER1 + CellClass::Spot_Index(Coord)`, so the
//     same crater type lands on different art in each quarter of the cell;
//   * a crater marked over a crater increments `SmudgeData` and clamps it at
//     **4**, before the `SMUDGE_NONE` test can place anything -- so a second
//     crater never replaces the first's type;
//   * a bib writes `Class->Type`/its cell number/`ToOwn` regardless of what is
//     in the cell, and `Disown` clears the cells a building left behind, except
//     a wall's smudge and a flagged cell's owner;
//   * `Read_INI` parses `TYPE,CELL,DATA` with `strtok`/`atoi`/`From_Name`, places
//     one object per entry and then applies the data value only when the cell
//     carries that smudge;
//   * `Write_INI` emits one `CELL=TYPE,CELL,DATA` entry per non-bib smudge cell,
//     in cell order, after clearing the section.
//
// The C++ side is the shipped `SMUDGE.CPP` over `smudgestub.h`; the Rust side
// is `rust/cnc_smudge`, translated from the same extraction. Both are driven
// with the same pool, the same type table, the same world reset and the same
// INI tables, and every resulting cell field, map counter, pool count and object
// field is compared on both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

#include "smudge.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_smudge_pool_init(int count);
void cnc_smudge_world_reset(int game_active);
void cnc_smudge_map_dims(int x, int y, int w, int h);
void cnc_smudge_map_clear(void);
void cnc_smudge_map_cell_set(int cell, int smudge, int smudge_data, int owner,
                             int overlay, int is_flagged);
int cnc_smudge_cell_smudge(int cell);
int cnc_smudge_cell_data(int cell);
int cnc_smudge_cell_owner(int cell);
int cnc_smudge_cell_overlay(int cell);
int cnc_smudge_cell_isflagged(int cell);
int cnc_smudge_cell_redraw(int cell);
int cnc_smudge_cell_flagged(int cell);
int cnc_smudge_map_flag_to_redraw(void);
int cnc_smudge_map_submit(void);
int cnc_smudge_map_remove(void);
int cnc_smudge_pool_active(void);
int cnc_smudge_pool_id(const void *object);
void cnc_smudge_init(void);
void cnc_smudge_type_set(int slot, int width, int height, int is_bib,
                         int is_crater, const char *name);
int cnc_smudge_type_width(int slot);
int cnc_smudge_type_height(int slot);
int cnc_smudge_type_isbib(int slot);
int cnc_smudge_type_iscrater(int slot);
const char *cnc_smudge_type_name(int slot);
void *cnc_smudge_new(int smudge_type, int pos, int house);
void *cnc_smudge_prepare(int smudge_type, uint32_t coord);
int cnc_smudge_mark(void *object, int mark);
void cnc_smudge_disown(void *object, int cell);
int cnc_smudge_rtti(const void *object);
int cnc_smudge_id(const void *object);
uint32_t cnc_smudge_coord(const void *object);
int cnc_smudge_is_active(const void *object);
int cnc_smudge_is_down(const void *object);
int cnc_smudge_is_in_limbo(const void *object);
int cnc_smudge_is_to_display(const void *object);
int cnc_smudge_class_type(const void *object);
int cnc_smudge_class_width(const void *object);
int cnc_smudge_class_height(const void *object);
int cnc_smudge_class_isbib(const void *object);
int cnc_smudge_class_iscrater(const void *object);
void cnc_smudge_ini_reset(void);
void cnc_smudge_ini_add(const char *section, const char *entry, const char *value);
int cnc_smudge_ini_count(const char *section);
const char *cnc_smudge_ini_entry(const char *section, int index);
const char *cnc_smudge_ini_value(const char *section, const char *entry);
void cnc_smudge_read_ini(void);
void cnc_smudge_write_ini(void);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, char const *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL [case %d] %s: expected %d, got %d\n",
		            case_index, what, expected, actual);
	}
}

void check_str(char const *expected, char const *actual, char const *what)
{
	checks++;
	if (expected == nullptr || actual == nullptr || std::strcmp(expected, actual) != 0) {
		failures++;
		std::printf("FAIL [case %d] %s: expected \"%s\", got \"%s\"\n",
		            case_index, what, expected ? expected : "(null)",
		            actual ? actual : "(null)");
	}
}

CellClass & cell_at(int index)
{
	return Map[(CELL)index];
}

void check_cell(int cell, char const *what)
{
	char label[128];
	std::snprintf(label, sizeof(label), "%s smudge @%d", what, cell);
	check_eq((int)cell_at(cell).Smudge, cnc_smudge_cell_smudge(cell), label);
	std::snprintf(label, sizeof(label), "%s data @%d", what, cell);
	check_eq((int)cell_at(cell).SmudgeData, cnc_smudge_cell_data(cell), label);
	std::snprintf(label, sizeof(label), "%s owner @%d", what, cell);
	check_eq((int)cell_at(cell).Owner, cnc_smudge_cell_owner(cell), label);
	std::snprintf(label, sizeof(label), "%s overlay @%d", what, cell);
	check_eq((int)cell_at(cell).Overlay, cnc_smudge_cell_overlay(cell), label);
	std::snprintf(label, sizeof(label), "%s isflagged @%d", what, cell);
	check_eq((int)cell_at(cell).IsFlagged, cnc_smudge_cell_isflagged(cell), label);
	std::snprintf(label, sizeof(label), "%s redraw @%d", what, cell);
	check_eq(cell_at(cell).RedrawCount, cnc_smudge_cell_redraw(cell), label);
	std::snprintf(label, sizeof(label), "%s flagged @%d", what, cell);
	check_eq((int)Map.Flagged[cell], cnc_smudge_cell_flagged(cell), label);
}

void check_map_counters(char const *what)
{
	char label[128];
	std::snprintf(label, sizeof(label), "%s flag_to_redraw", what);
	check_eq(Map.FlagToRedraw, cnc_smudge_map_flag_to_redraw(), label);
	std::snprintf(label, sizeof(label), "%s submit", what);
	check_eq(Map.SubmitCount, cnc_smudge_map_submit(), label);
	std::snprintf(label, sizeof(label), "%s remove", what);
	check_eq(Map.RemoveCount, cnc_smudge_map_remove(), label);
	std::snprintf(label, sizeof(label), "%s pool active", what);
	check_eq(Smudges.ActiveCount, cnc_smudge_pool_active(), label);
}

alignas(SmudgeClass) unsigned char Pool[sizeof(SmudgeClass) * SMUDGE_POOL_CAP];

CCINIClass Ini;

/// Both worlds at the shipped defaults: an empty pool, the lazily-built type
/// table, a 128 by 128 map of default cells, `GameActive` false, no pending
/// strtok and an empty INI.
void both_reset()
{
	GameActive = false;
	Map = MapClass();
	SmudgeTypes = SmudgeTypeHeapClass();
	OverlayTypeRef = OverlayTypeClass();
	Smudges = SmudgeHeapClass();
	Smudges.Set_Heap(Pool, SMUDGE_POOL_CAP, (int)sizeof(SmudgeClass));
	SmudgeStrtokState = NULL;
	Ini = CCINIClass();

	cnc_smudge_pool_init(SMUDGE_POOL_CAP);
	cnc_smudge_world_reset(0);
	cnc_smudge_map_clear();
	cnc_smudge_ini_reset();
}

/// `ToOwn` is a static of the unit, not of the object, and the harness does not
/// reset it between cases; the selectable houses are ordered so a stale value
/// would show up in the bib owner comparison.
void both_active()
{
	GameActive = true;
	cnc_smudge_world_reset(1);
}

void set_cell(int cell, int smudge, int data, int owner, int overlay, int flagged)
{
	cell_at(cell).Smudge = (SmudgeType)smudge;
	cell_at(cell).SmudgeData = (unsigned char)data;
	cell_at(cell).Owner = (HousesType)owner;
	cell_at(cell).Overlay = (OverlayType)overlay;
	cell_at(cell).IsFlagged = flagged != 0;
	cnc_smudge_map_cell_set(cell, smudge, data, owner, overlay, flagged);
}

/// One ordered INI entry, added to both tables.
void add_ini(char const *section, char const *entry, char const *value)
{
	Ini.Add_Entry(section, entry, value);
	cnc_smudge_ini_add(section, entry, value);
}

/// The whole INI compared: count, then every key and value in order.
void check_ini(char const *what)
{
	char label[128];
	std::snprintf(label, sizeof(label), "%s ini count", what);
	check_eq(Ini.Entry_Count("SMUDGE"), cnc_smudge_ini_count("SMUDGE"), label);
	int count = Ini.Entry_Count("SMUDGE");
	for (int i = 0; i < count; i++) {
		char const *entry = Ini.Get_Entry("SMUDGE", i);
		std::snprintf(label, sizeof(label), "%s ini entry %d", what, i);
		check_str(entry, cnc_smudge_ini_entry("SMUDGE", i), label);
		// The value is fetched through Get_String, the unit's own reader.
		char buffer[192];
		Ini.Get_String("SMUDGE", entry, NULL, buffer, sizeof(buffer));
		std::snprintf(label, sizeof(label), "%s ini value for %s", what, entry);
		check_str(buffer, cnc_smudge_ini_value("SMUDGE", entry), label);
	}
}

/// A coordinate with a chosen sub-cell lepton pair in its chosen cell.
COORDINATE coord_in_cell(int cellx, int celly, int lx, int ly)
{
	COORDINATE base = Cell_Coord(XY_Cell(cellx, celly));
	return ((base & 0xFF00FF00U) | ((unsigned)(lx & 0xFF))
	        | (((unsigned)(ly & 0xFF)) << 16));
}

void check_object(char const *what, SmudgeClass const *cpp_object, void const *rust_object)
{
	char label[128];
	if (cpp_object == NULL || rust_object == NULL) {
		check_eq(cpp_object == NULL, rust_object == NULL, what);
		return;
	}
	std::snprintf(label, sizeof(label), "%s rtti", what);
	check_eq((int)cpp_object->RTTI, cnc_smudge_rtti(rust_object), label);
	std::snprintf(label, sizeof(label), "%s id", what);
	check_eq(cpp_object->ID, cnc_smudge_id(rust_object), label);
	std::snprintf(label, sizeof(label), "%s coord", what);
	check_eq((int)cpp_object->Coord, (int)cnc_smudge_coord(rust_object), label);
	std::snprintf(label, sizeof(label), "%s active", what);
	check_eq((int)cpp_object->IsActive, cnc_smudge_is_active(rust_object), label);
	std::snprintf(label, sizeof(label), "%s down", what);
	check_eq((int)cpp_object->IsDown, cnc_smudge_is_down(rust_object), label);
	std::snprintf(label, sizeof(label), "%s in limbo", what);
	check_eq((int)cpp_object->IsInLimbo, cnc_smudge_is_in_limbo(rust_object), label);
	std::snprintf(label, sizeof(label), "%s to display", what);
	check_eq((int)cpp_object->IsToDisplay, cnc_smudge_is_to_display(rust_object),
	         label);
	std::snprintf(label, sizeof(label), "%s class type", what);
	check_eq(cpp_object->Class ? (int)cpp_object->Class->Type : -999,
	         cpp_object->Class ? cnc_smudge_class_type(rust_object) : -999, label);
}

} // namespace

int main()
{
	// -------------------------------------------------------------------
	std::printf("==> the smudge type table, as SDATA.CPP builds it\n");
	both_reset();
	for (int i = 0; i < 15; i++) {
		SmudgeTypeClass const *cpp_type = SmudgeTypes.Ptr(i);
		char label[96];
		std::snprintf(label, sizeof(label), "type %d width", i);
		check_eq(cpp_type->Width, cnc_smudge_type_width(i), label);
		std::snprintf(label, sizeof(label), "type %d height", i);
		check_eq(cpp_type->Height, cnc_smudge_type_height(i), label);
		std::snprintf(label, sizeof(label), "type %d isbib", i);
		check_eq((int)cpp_type->IsBib, cnc_smudge_type_isbib(i), label);
		std::snprintf(label, sizeof(label), "type %d iscrater", i);
		check_eq((int)cpp_type->IsCrater, cnc_smudge_type_iscrater(i), label);
		std::snprintf(label, sizeof(label), "type %d name", i);
		check_str(cpp_type->IniName, cnc_smudge_type_name(i), label);
	}
	// The shipped layout: six craters and six scorches at 1x1, three bibs.
	for (int i = 0; i < 6; i++) {
		check_eq(1, (int)SmudgeTypes.Ptr(i)->Width, "a crater is one cell wide");
		check_eq(1, (int)SmudgeTypes.Ptr(i)->Height, "a crater is one cell tall");
		check_eq(1, (int)SmudgeTypes.Ptr(i)->IsCrater, "and is a crater");
		check_eq(0, (int)SmudgeTypes.Ptr(i)->IsBib, "and is not a bib");
	}
	for (int i = 6; i < 12; i++) {
		check_eq(0, (int)SmudgeTypes.Ptr(i)->IsCrater, "a scorch is not a crater");
		check_eq(0, (int)SmudgeTypes.Ptr(i)->IsBib, "a scorch is not a bib");
	}
	check_eq(4, (int)SmudgeTypes.Ptr(12)->Width, "BIB1 is four cells wide");
	check_eq(2, (int)SmudgeTypes.Ptr(12)->Height, "BIB1 is two cells tall");
	check_eq(3, (int)SmudgeTypes.Ptr(13)->Width, "BIB2 is three cells wide");
	check_eq(2, (int)SmudgeTypes.Ptr(13)->Height, "BIB2 is two cells tall");
	check_eq(2, (int)SmudgeTypes.Ptr(14)->Width, "BIB3 is two cells wide");
	check_eq(2, (int)SmudgeTypes.Ptr(14)->Height, "BIB3 is two cells tall");
	check_eq(1, (int)SmudgeTypes.Ptr(12)->IsBib, "and each is a bib");

	// -------------------------------------------------------------------
	std::printf("==> a placed smudge deletes itself and writes the map\n");
	{
		int cells[][2] = {{0, 0}, {5, 7}, {10, 10}, {60, 60}, {120, 120}};
		HousesType houses[] = {HOUSE_NONE, HOUSE_GOOD, HOUSE_USSR};
		for (int type = 0; type < 15; type++) {
			for (unsigned ci = 0; ci < sizeof(cells) / sizeof(cells[0]); ci++) {
				for (unsigned hi = 0; hi < sizeof(houses) / sizeof(houses[0]); hi++) {
					case_index++;
					both_reset();
					both_active();
					CELL cell = XY_Cell(cells[ci][0], cells[ci][1]);
					COORDINATE pos = Cell_Coord(cell);
					SmudgeClass *cpp_object = new SmudgeClass(
						(SmudgeType)type, pos, houses[hi]);
					void *rust_object = cnc_smudge_new(type, (int)pos, (int)houses[hi]);
					check_object("placed", cpp_object, rust_object);
					char label[96];
					std::snprintf(label, sizeof(label), "type %d house %d",
					              type, (int)houses[hi]);
					// The footprint plus one cell of margin each way.
					SmudgeTypeClass const *shape = SmudgeTypes.Ptr(type);
					int origin = (int)cell;
					for (int h = -1; h <= shape->Height; h++) {
						for (int w = -1; w <= shape->Width; w++) {
							int probe = origin + w + h * MAP_CELL_W;
							if (probe < 0 || probe >= MAP_CELL_TOTAL) continue;
							check_cell(probe, label);
						}
					}
					check_map_counters(label);
				}
			}
		}
		// The freshly placed cell carries the crater art the constructor chose.
		both_reset();
		both_active();
		COORDINATE centre = Cell_Coord(XY_Cell(5, 7));
		new SmudgeClass(SMUDGE_CRATER1, centre);
		cnc_smudge_new(SMUDGE_CRATER1, (int)centre, (int)HOUSE_NONE);
		check_eq(0, (int)cell_at(XY_Cell(5, 7)).Smudge,
		         "a centred crater takes the centre index");
		check_eq(1, cell_at(XY_Cell(5, 7)).RedrawCount, "and flags the cell for redraw");
		check_eq(1, (int)Map.Flagged[XY_Cell(5, 7)], "through Map.Flag_Cell");
	}

	// -------------------------------------------------------------------
	std::printf("==> a crater deepens an existing crater, and clamps at 4\n");
	{
		int leptons[] = {0, 64, 128, 129, 192, 255};
		int data_values[] = {0, 1, 2, 3, 4, 7};
		for (int lx : leptons) {
			for (int ly : leptons) {
				for (int data : data_values) {
					case_index++;
					both_reset();
					both_active();
					int cell = XY_Cell(6, 6);
					set_cell(cell, SMUDGE_CRATER2, data, HOUSE_GREECE,
					         OVERLAY_NONE, 0);
					COORDINATE pos = coord_in_cell(6, 6, lx, ly);
					new SmudgeClass(SMUDGE_CRATER1, pos, HOUSE_GOOD);
					cnc_smudge_new(SMUDGE_CRATER1, (int)pos, (int)HOUSE_GOOD);
					check_cell(cell, "crater over crater");
					// Read off the shipped rule: data increments then clamps at 4,
					// the type is untouched, and the owner is untouched.
					check_eq((int)SMUDGE_CRATER2, (int)cell_at(cell).Smudge,
					         "an existing crater is never replaced");
					check_eq(data >= 4 ? 4 : data + 1, (int)cell_at(cell).SmudgeData,
					         "the depth increments and clamps at 4");
					check_eq((int)HOUSE_GREECE, (int)cell_at(cell).Owner,
					         "and the crater path leaves the owner alone");
				}
			}
		}
	}

	// -------------------------------------------------------------------
	std::printf("==> the crater sub-index selects the art\n");
	{
		// `Spot_Index` answers 0 within 60 leptons of the centre, else 1..4 from
		// the quadrant. `SMUDGE_CRATER1 + index` is the written type.
		int probes[][2] = {{128, 128}, {0, 0}, {255, 0}, {0, 255}, {255, 255},
		                   {64, 64}, {192, 192}, {128, 0}, {0, 128}};
		for (unsigned i = 0; i < sizeof(probes) / sizeof(probes[0]); i++) {
			case_index++;
			both_reset();
			both_active();
			int cell = XY_Cell(8, 9);
			COORDINATE pos = coord_in_cell(8, 9, probes[i][0], probes[i][1]);
			int expected = CellClass::Spot_Index(pos);
			new SmudgeClass(SMUDGE_CRATER1, pos);
			cnc_smudge_new(SMUDGE_CRATER1, (int)pos, (int)HOUSE_NONE);
			check_eq((int)SMUDGE_CRATER1 + expected, (int)cell_at(cell).Smudge,
			         "the crater art is CRATER1 plus the sub-index");
			check_cell(cell, "crater sub-index");
		}
	}

	// -------------------------------------------------------------------
	std::printf("==> a wall blocks the non-bib placement\n");
	{
		int overlays[] = {OVERLAY_NONE, OVERLAY_SANDBAG_WALL, OVERLAY_BRICK_WALL,
		                  OVERLAY_FENCE, OVERLAY_GOLD1};
		for (int overlay : overlays) {
			case_index++;
			both_reset();
			both_active();
			int cell = XY_Cell(4, 4);
			set_cell(cell, SMUDGE_NONE, 0, HOUSE_NONE, overlay, 0);
			new SmudgeClass(SMUDGE_SCORCH1, Cell_Coord(cell), HOUSE_GOOD);
			cnc_smudge_new(SMUDGE_SCORCH1, (int)Cell_Coord(cell), (int)HOUSE_GOOD);
			check_cell(cell, "wall gate");
			if (overlay >= OVERLAY_SANDBAG_WALL && overlay <= OVERLAY_WOOD_WALL) {
				check_eq((int)SMUDGE_NONE, (int)cell_at(cell).Smudge,
				         "a wall keeps the smudge off the cell");
			} else if (overlay == OVERLAY_FENCE) {
				check_eq((int)SMUDGE_NONE, (int)cell_at(cell).Smudge,
				         "the fence is a wall too");
			} else if (overlay == OVERLAY_GOLD1) {
				check_eq((int)SMUDGE_SCORCH1, (int)cell_at(cell).Smudge,
				         "a non-wall overlay does not block");
			}
			// The deep crater type is still a crater; the wall test runs first.
			check_eq(1, cell_at(cell).RedrawCount, "the cell is still flagged for redraw");
		}
	}

	// -------------------------------------------------------------------
	std::printf("==> a non-crater does not touch an occupied cell\n");
	{
		case_index++;
		both_reset();
		both_active();
		int cell = XY_Cell(3, 3);
		set_cell(cell, SMUDGE_CRATER2, 2, HOUSE_FRANCE, OVERLAY_NONE, 0);
		new SmudgeClass(SMUDGE_SCORCH2, Cell_Coord(cell), HOUSE_GOOD);
		cnc_smudge_new(SMUDGE_SCORCH2, (int)Cell_Coord(cell), (int)HOUSE_GOOD);
		check_cell(cell, "scorch over crater");
		check_eq((int)SMUDGE_CRATER2, (int)cell_at(cell).Smudge,
		         "the occupied cell keeps its smudge");
		check_eq(2, (int)cell_at(cell).SmudgeData, "and its data");
		check_eq((int)HOUSE_FRANCE, (int)cell_at(cell).Owner, "and its owner");
	}

	// -------------------------------------------------------------------
	std::printf("==> a bib writes its cells, and Disown clears them\n");
	{
		int cells[][2] = {{10, 10}, {20, 20}, {100, 100}};
		for (unsigned ci = 0; ci < sizeof(cells) / sizeof(cells[0]); ci++) {
			for (int type = 12; type < 15; type++) {
				case_index++;
				both_reset();
				both_active();
				int cell = XY_Cell(cells[ci][0], cells[ci][1]);
				HousesType house = (type == 12) ? HOUSE_USSR
				                 : (type == 13) ? HOUSE_SPAIN : HOUSE_BAD;
				new SmudgeClass((SmudgeType)type, Cell_Coord(cell), house);
				cnc_smudge_new(type, (int)Cell_Coord(cell), (int)house);
				SmudgeTypeClass const *shape = SmudgeTypes.Ptr(type);
				for (int h = 0; h < shape->Height; h++) {
					for (int w = 0; w < shape->Width; w++) {
						int probe = cell + w + h * MAP_CELL_W;
						check_cell(probe, "bib placement");
						if (Map.In_Radar((CELL)probe)) {
							check_eq((int)type, (int)cell_at(probe).Smudge,
							         "a bib writes its own type");
							check_eq(w + h * shape->Width, (int)cell_at(probe).SmudgeData,
							         "and its cell number");
							check_eq((int)house, (int)cell_at(probe).Owner,
							         "and the disown owner");
						}
					}
				}

				// Disown the temporary bib. Half the cells are flagged, one is a
				// wall: the flagged cell keeps its owner, the wall keeps its smudge.
				int flagged = Map.In_Radar((CELL)(cell + MAP_CELL_W))
				            ? cell + MAP_CELL_W : cell;
				int walled = Map.In_Radar((CELL)(cell + 1)) ? cell + 1 : cell;
				set_cell(flagged, cell_at(flagged).Smudge, cell_at(flagged).SmudgeData,
				         house, cell_at(flagged).Overlay, 1);
				set_cell(walled, cell_at(walled).Smudge, cell_at(walled).SmudgeData,
				         house, OVERLAY_BRICK_WALL, 0);
				SmudgeClass *cpp_temp = new SmudgeClass((SmudgeType)type);
				void *rust_temp = cnc_smudge_prepare(type, 0);
				cpp_temp->Disown((CELL)cell);
				cnc_smudge_disown(rust_temp, cell);
				for (int h = 0; h < shape->Height; h++) {
					for (int w = 0; w < shape->Width; w++) {
						int probe = cell + w + h * MAP_CELL_W;
						check_cell(probe, "bib disown");
						if (!Map.In_Radar((CELL)probe)) continue;
						if (probe == walled) {
							check_eq((int)type, (int)cell_at(probe).Smudge,
							         "a wall keeps its bib smudge");
						} else {
							check_eq((int)SMUDGE_NONE, (int)cell_at(probe).Smudge,
							         "Disown clears the smudge");
							check_eq(0, (int)cell_at(probe).SmudgeData,
							         "and the data");
							if (probe == flagged) {
								check_eq((int)house, (int)cell_at(probe).Owner,
								         "a flagged cell keeps its owner");
							} else {
								check_eq((int)HOUSE_NONE, (int)cell_at(probe).Owner,
								         "an unflagged cell loses its owner");
							}
						}
					}
				}
				Smudges.Free(cpp_temp);
			}
		}
	}

	// -------------------------------------------------------------------
	std::printf("==> Init frees the pool, and the next slot is 0\n");
	{
		case_index++;
		both_reset();
		both_active();
		SmudgeClass *cpp_a = new SmudgeClass(SMUDGE_CRATER1);
		SmudgeClass *cpp_b = new SmudgeClass(SMUDGE_SCORCH1);
		void *rust_a = cnc_smudge_prepare(SMUDGE_CRATER1, 0);
		void *rust_b = cnc_smudge_prepare(SMUDGE_SCORCH1, 0);
		(void)cpp_a; (void)cpp_b; (void)rust_a; (void)rust_b;
		check_eq(2, Smudges.ActiveCount, "two limbo objects are live");
		check_eq(2, cnc_smudge_pool_active(), "on both sides");
		SmudgeClass::Init();
		cnc_smudge_init();
		check_eq(0, Smudges.ActiveCount, "Init frees the pool");
		check_eq(0, cnc_smudge_pool_active(), "on both sides");
		void *rust_next = cnc_smudge_prepare(SMUDGE_BIB1, 0);
		SmudgeClass *cpp_next = new SmudgeClass(SMUDGE_BIB1);
		check_eq(cpp_next->ID, cnc_smudge_id(rust_next), "the next slot is 0");
		check_eq(0, cpp_next->ID, "and that is the shipped first slot");
		check_eq(1, cnc_smudge_pool_active(), "with one live slot");
		(void)rust_next;
	}

	// -------------------------------------------------------------------
	std::printf("==> Mark(MARK_UP) on a placed object touches no cell\n");
	{
		case_index++;
		both_reset();
		both_active();
		int cell = XY_Cell(7, 8);
		set_cell(cell, SMUDGE_CRATER3, 1, HOUSE_UKRAINE, OVERLAY_NONE, 0);
		SmudgeClass *cpp_object = new SmudgeClass(SMUDGE_CRATER3);
		void *rust_object = cnc_smudge_prepare(SMUDGE_CRATER3, Cell_Coord(cell));
		cpp_object->Coord = Cell_Coord(cell);
		cpp_object->IsInLimbo = false;
		cpp_object->IsDown = true;
		int cpp_result = cpp_object->Mark(MARK_UP);
		int rust_result = cnc_smudge_mark(rust_object, MARK_UP);
		check_eq(cpp_result, rust_result, "Mark(UP) answers the same");
		check_eq(0, cpp_result, "and the answer is false: only MARK_DOWN places");
		check_eq(0, (int)cpp_object->IsDown, "the object is marked up");
		check_eq(0, cnc_smudge_is_down(rust_object), "on both sides");
		check_eq((int)SMUDGE_CRATER3, (int)cell_at(cell).Smudge,
		         "the cell's smudge is untouched");
		check_eq(1, (int)cell_at(cell).SmudgeData, "and its data");
		check_cell(cell, "mark up");
		check_map_counters("mark up");
	}

	// -------------------------------------------------------------------
	std::printf("==> Mark(CHANGE) re-renders without touching the cells\n");
	{
		case_index++;
		both_reset();
		both_active();
		int cell = XY_Cell(7, 8);
		set_cell(cell, SMUDGE_SCORCH3, 4, HOUSE_BAD, OVERLAY_NONE, 0);
		SmudgeClass *cpp_object = new SmudgeClass(SMUDGE_SCORCH3);
		void *rust_object = cnc_smudge_prepare(SMUDGE_SCORCH3, Cell_Coord(cell));
		cpp_object->Coord = Cell_Coord(cell);
		cpp_object->IsInLimbo = false;
		cpp_object->IsDown = true;
		int cpp_result = cpp_object->Mark(MARK_CHANGE);
		int rust_result = cnc_smudge_mark(rust_object, MARK_CHANGE);
		check_eq(cpp_result, rust_result, "Mark(CHANGE) answers the same");
		check_eq(1, cnc_smudge_is_to_display(rust_object),
		         "and the object is flagged to display");
		check_cell(cell, "mark change");
	}

	// -------------------------------------------------------------------
	std::printf("==> Read_INI parses and places one object per entry\n");
	{
		case_index++;
		both_reset();
		both_active();
		Ini = CCINIClass();
		cnc_smudge_ini_reset();
		add_ini("SMUDGE", "1", "CR1,129,7");
		add_ini("SMUDGE", "2", "BIB1,258,0");
		add_ini("SMUDGE", "3", "bogus,300,0");
		add_ini("SMUDGE", "4", "CR1");
		add_ini("SMUDGE", "5", "CR2,301,9");
		add_ini("SMUDGE", "6", "CR1,302,0");
		add_ini("SMUDGE", "7", "CR1,303,9");
		add_ini("OTHER", "7", "CR3,400,0");
		SmudgeClass::Read_INI(Ini);
		cnc_smudge_read_ini();
		for (int cell = 128; cell < 305; cell++) {
			check_cell(cell, "read ini");
		}
		for (int cell = 258; cell <= 258 + 3 + MAP_CELL_W; cell++) {
			check_cell(cell, "read ini bib");
		}
		check_eq(7, (int)cell_at(129).SmudgeData,
		         "the third field overrides the placed cell's data");
		// Read off the shipped rule: the data is applied only when the cell's
		// smudge equals the *requested* type. A centre placement of CRATER1 is
		// the same type, so the data lands; a CRATER2 entry is placed as
		// CRATER1 and the mismatch keeps the data at zero.
		check_eq((int)SMUDGE_CRATER1, (int)cell_at(301).Smudge,
		         "a crater takes CRATER1 plus the sub-index");
		check_eq(0, (int)cell_at(301).SmudgeData,
		         "a differing requested type does not apply the data");
		check_eq((int)SMUDGE_CRATER1, (int)cell_at(303).Smudge,
		         "a centred CRATER1 places as CRATER1");
		check_eq(9, (int)cell_at(303).SmudgeData,
		         "so its data value is applied");
		check_eq(0, (int)cell_at(302).SmudgeData, "a zero data value is not applied");
		check_eq((int)SMUDGE_NONE, (int)cell_at(300).Smudge,
		         "an unknown type places nothing");
		check_eq((int)SMUDGE_NONE, (int)cell_at(400).Smudge,
		         "another section is not read");
		check_eq(0, cnc_smudge_pool_active(), "each placed object deleted itself");
		check_map_counters("read ini");
	}

	// -------------------------------------------------------------------
	std::printf("==> Write_INI emits the non-bib cells in order\n");
	{
		case_index++;
		both_reset();
		both_active();
		Ini = CCINIClass();
		cnc_smudge_ini_reset();
		add_ini("SMUDGE", "999", "stale,999,0");
		set_cell(129, SMUDGE_CRATER1, 2, HOUSE_NONE, OVERLAY_NONE, 0);
		set_cell(300, SMUDGE_SCORCH2, 9, HOUSE_NONE, OVERLAY_NONE, 0);
		set_cell(500, SMUDGE_BIB1, 0, HOUSE_USSR, OVERLAY_NONE, 0);
		set_cell(700, SMUDGE_NONE, 0, HOUSE_NONE, OVERLAY_NONE, 0);
		SmudgeClass::Write_INI(Ini);
		cnc_smudge_write_ini();
		check_ini("write ini");
		check_eq(2, Ini.Entry_Count("SMUDGE"),
		         "two non-bib smudge cells, the bib skipped");
		check_str("129", Ini.Get_Entry("SMUDGE", 0),
		          "the first key is the first cell");
		check_str("300", Ini.Get_Entry("SMUDGE", 1),
		          "and the second key the second cell");
		{
			char buffer[192];
			Ini.Get_String("SMUDGE", "129", NULL, buffer, sizeof(buffer));
			check_str("CR1,129,2", buffer, "the first value");
			Ini.Get_String("SMUDGE", "300", NULL, buffer, sizeof(buffer));
			check_str("SC2,300,9", buffer, "the second value");
		}
		check_eq(0, Ini.Entry_Count("STALE"), "the stale key was cleared");
	}

	// -------------------------------------------------------------------
	std::printf("==> the pool's operator new refuses an exhausted heap\n");
	{
		case_index++;
		both_reset();
		both_active();
		SmudgeClass *cpp_objects[SMUDGE_POOL_CAP];
		void *rust_objects[SMUDGE_POOL_CAP];
		for (int i = 0; i < SMUDGE_POOL_CAP; i++) {
			cpp_objects[i] = new SmudgeClass(SMUDGE_CRATER1);
			rust_objects[i] = cnc_smudge_prepare(SMUDGE_CRATER1, 0);
			if (cpp_objects[i] == NULL || rust_objects[i] == NULL) {
				check_eq(0, 1, "a pool slot was available");
			}
			check_eq(cpp_objects[i]->ID, cnc_smudge_id(rust_objects[i]),
			         "each slot has the same index");
			check_eq(i, cpp_objects[i]->ID, "and slots are handed out in order");
		}
		check_eq(SMUDGE_POOL_CAP, Smudges.ActiveCount, "the pool is full");
		check_eq(SMUDGE_POOL_CAP, cnc_smudge_pool_active(), "on both sides");
		// The shipped new-expression does not test for a null operator new, so
		// the C++ side asks the heap directly; the Rust `new` wrapper does test.
		check_eq(1, Smudges.Allocate() == NULL ? 1 : 0,
		         "an exhausted pool answers null");
		void *rust_overflow = cnc_smudge_new(SMUDGE_CRATER1, -1, (int)HOUSE_NONE);
		check_eq(1, rust_overflow == NULL ? 1 : 0, "on both sides");
		SmudgeClass::Init();
		cnc_smudge_init();
		check_eq(0, Smudges.ActiveCount, "Init frees every slot");
		check_eq(0, cnc_smudge_pool_active(), "on both sides");
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
