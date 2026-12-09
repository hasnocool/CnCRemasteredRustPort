// Differential test: TIBERIANDAWN/ODATA.CPP vs the cpp2rust translation.
//
// Both halves are driven through `From_Name`, every table row's constructor
// state, `Init`'s theatre-suffix names, `Occupy_List`, `Radar_Icon`,
// `Coord_Fixup`, the two factories and `Draw_It`, and every return value and
// recorded argument is compared.
//
// The collaborators are recorded by `odatastub.cpp`, which both halves
// compile. `OverlayClass`'s shipped body lives in `OVERLAY.CPP`, not this
// unit, so its stub records the constructor arguments.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/odata_td -Icpp/win32shim \
//     cpp/harness/odata_td_diff.cpp cpp/extracted/odata_td/odata.cpp \
//     cpp/extracted/odata_td/odatastub.cpp \
//     rust/target/release/libcnc_odata_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_odata_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>

#include "odatastub.h"

extern "C" {
void cnc_odata_td_record_reset();
CNC_Overlay_Record const * cnc_odata_td_record_get();
int cnc_odata_td_from_name(char const * name);
OverlayTypeClass const * cnc_odata_td_as_reference(int type);
struct RowView {
	int Type, Name, FullName, Land, DamageLevels, DamagePoints;
	int IsTheater, IsWall, IsHigh, IsTiberium, IsWooden, IsCrate;
	int IsRadarVisible, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget;
	int IsInsignificant, IsImmune, IsFlammable, IsSentient;
	int Armor, MaxStrength;
	char const * IniName;
};
RowView cnc_odata_td_row(int type);
void cnc_odata_td_init(int theater);
void cnc_odata_td_one_time();
int cnc_odata_td_create_and_place(int type, int cell);
ObjectClass * cnc_odata_td_create_one_of(int type);
short const * cnc_odata_td_occupy_list(int type);
unsigned char * cnc_odata_td_radar_icon(int type, int data);
void cnc_odata_td_draw_it(int type, int x, int y, int data);
unsigned cnc_odata_td_coord_fixup(int type, unsigned coord);
void cnc_odata_td_set_last_theater(int theater);
void cnc_odata_td_set_map(int x, int y);
void cnc_odata_td_set_radar_icon(int type, void * ptr);
void cnc_odata_td_set_image_data(int type, void * ptr);
}

namespace {

int checks = 0;
int failures = 0;

void check_int(int cpp, int rust, char const *what) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
}

void check_str(char const *cpp, char const *rust, char const *what) {
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		std::printf("FAIL %s: cpp=%s rust=%s\n", what, cpp, rust);
		failures++;
	}
}

void reset_both() {
	CNC_Overlay_Record_Reset();
	cnc_odata_td_record_reset();
}

void compare_records(char const *what) {
	CNC_Overlay_Record const *cpp = CNC_Overlay_Record_Get();
	CNC_Overlay_Record const *rust = cnc_odata_td_record_get();
	check_int(cpp->RetrieveCalls, rust->RetrieveCalls, what);
	check_str(cpp->RetrieveName, rust->RetrieveName, what);
	for (int i = 0; i < 32; i++) {
		check_str(cpp->RetrieveNames[i], rust->RetrieveNames[i], what);
	}
	check_int(cpp->RadarIconCalls, rust->RadarIconCalls, what);
	check_int(cpp->RadarShape != 0, rust->RadarShape != 0, what);
	check_int(cpp->RadarFrame, rust->RadarFrame, what);
	check_int(cpp->RadarFrames, rust->RadarFrames, what);
	check_int(cpp->RadarZoom, rust->RadarZoom, what);
	check_int(cpp->DrawCalls, rust->DrawCalls, what);
	check_int(cpp->DrawShape, rust->DrawShape, what);
	check_int(cpp->DrawFrame, rust->DrawFrame, what);
	check_int(cpp->DrawX, rust->DrawX, what);
	check_int(cpp->DrawY, rust->DrawY, what);
	check_int(cpp->DrawFlags, rust->DrawFlags, what);
	check_int(cpp->OverlayConstructed, rust->OverlayConstructed, what);
	check_int(cpp->OverlayType, rust->OverlayType, what);
	check_int(cpp->OverlayCell, rust->OverlayCell, what);
}

void compare_row(int type, char const *what) {
	OverlayTypeClass const &cpp = OverlayTypeClass::As_Reference((OverlayType)type);
	RowView rust = cnc_odata_td_row(type);
	check_int((int)cpp.Type, rust.Type, what);
	check_str(cpp.IniName, rust.IniName, what);
	check_int(cpp.Name, rust.Name, what);
	check_int(cpp.FullName, rust.FullName, what);
	check_int((int)cpp.Land, rust.Land, what);
	check_int(cpp.DamageLevels, rust.DamageLevels, what);
	check_int(cpp.DamagePoints, rust.DamagePoints, what);
	check_int(cpp.IsTheater, rust.IsTheater, what);
	check_int(cpp.IsWall, rust.IsWall, what);
	check_int(cpp.IsHigh, rust.IsHigh, what);
	check_int(cpp.IsTiberium, rust.IsTiberium, what);
	check_int(cpp.IsWooden, rust.IsWooden, what);
	check_int(cpp.IsCrate, rust.IsCrate, what);
	check_int(cpp.IsRadarVisible, rust.IsRadarVisible, what);
	check_int(cpp.IsCrushable, rust.IsCrushable, what);
	check_int(cpp.IsStealthy, rust.IsStealthy, what);
	check_int(cpp.IsSelectable, rust.IsSelectable, what);
	check_int(cpp.IsLegalTarget, rust.IsLegalTarget, what);
	check_int(cpp.IsInsignificant, rust.IsInsignificant, what);
	check_int(cpp.IsImmune, rust.IsImmune, what);
	check_int(cpp.IsFlammable, rust.IsFlammable, what);
	check_int(cpp.IsSentient, rust.IsSentient, what);
	check_int((int)cpp.Armor, rust.Armor, what);
	check_int(cpp.MaxStrength, rust.MaxStrength, what);
}

} // namespace

int main() {
	// Every table row, in enum order.
	for (int type = 0; type < OVERLAY_COUNT; type++) {
		compare_row(type, "table row");
	}

	// From_Name: case-insensitive, unknown and null.
	check_int(OverlayTypeClass::From_Name("ROAD"), cnc_odata_td_from_name("ROAD"),
		"from exact");
	check_int(OverlayTypeClass::From_Name("road"), cnc_odata_td_from_name("road"),
		"from case");
	check_int(OverlayTypeClass::From_Name("SBAG"), cnc_odata_td_from_name("SBAG"),
		"from later");
	check_int(OverlayTypeClass::From_Name("nope"), cnc_odata_td_from_name("nope"),
		"from unknown");
	check_int(OverlayTypeClass::From_Name(NULL), cnc_odata_td_from_name(NULL),
		"from null");

	// Init: both theatres, every computed name and the radar-icon calls.
	LastTheater = THEATER_NONE;
	cnc_odata_td_set_last_theater(THEATER_NONE);
	reset_both();
	OverlayTypeClass::Init(THEATER_DESERT);
	cnc_odata_td_init(THEATER_DESERT);
	compare_records("init desert");

	LastTheater = THEATER_NONE;
	cnc_odata_td_set_last_theater(THEATER_NONE);
	reset_both();
	OverlayTypeClass::Init(THEATER_WINTER);
	cnc_odata_td_init(THEATER_WINTER);
	compare_records("init winter");

	// Occupy_List and Coord_Fixup.
	short const *cpp_list = OverlayTypeClass::As_Reference(OVERLAY_SANDBAG_WALL).Occupy_List(false);
	short const *rust_list = cnc_odata_td_occupy_list(OVERLAY_SANDBAG_WALL);
	check_int(cpp_list[0], rust_list[0], "occupy first");
	check_int(cpp_list[1], rust_list[1], "occupy eol");
	check_int((int)OverlayTypeClass::As_Reference(OVERLAY_ROAD).Coord_Fixup(0x11223344),
		(int)cnc_odata_td_coord_fixup(OVERLAY_ROAD, 0x11223344), "coord fixup");

	// Factories.
	reset_both();
	bool cpp_placed = OverlayTypeClass::As_Reference(OVERLAY_SANDBAG_WALL).Create_And_Place(123);
	int rust_placed = cnc_odata_td_create_and_place(OVERLAY_SANDBAG_WALL, 123);
	check_int(cpp_placed ? 1 : 0, rust_placed, "place return");
	compare_records("create and place");

	reset_both();
	ObjectClass *cpp_one = OverlayTypeClass::As_Reference(OVERLAY_ROAD).Create_One_Of(NULL);
	ObjectClass *rust_one = cnc_odata_td_create_one_of(OVERLAY_ROAD);
	check_int(cpp_one != NULL, rust_one != NULL, "one of non-null");
	compare_records("create one of");

	// Draw_It with a fixed image token and the map origin.
	Map.TacPixelX = 100;
	Map.TacPixelY = 200;
	cnc_odata_td_set_map(100, 200);
	const_cast<OverlayTypeClass &>(OverlayTypeClass::As_Reference(OVERLAY_SANDBAG_WALL)).ImageData =
		(void const *)0x1234;
	cnc_odata_td_set_image_data(OVERLAY_SANDBAG_WALL, (void *)0x1234);
	reset_both();
	OverlayTypeClass::As_Reference(OVERLAY_SANDBAG_WALL).Draw_It(10, 20, 7);
	cnc_odata_td_draw_it(OVERLAY_SANDBAG_WALL, 10, 20, 7);
	compare_records("draw it");

	// Radar_Icon's pointer arithmetic, relative to each side's own base.
	unsigned char cpp_base[64] = {0};
	unsigned char rust_base[64] = {0};
	const_cast<OverlayTypeClass &>(OverlayTypeClass::As_Reference(OVERLAY_ROAD)).RadarIcon = cpp_base;
	cnc_odata_td_set_radar_icon(OVERLAY_ROAD, rust_base);
	unsigned char *cpp_icon = OverlayTypeClass::As_Reference(OVERLAY_ROAD).Radar_Icon(3);
	unsigned char *rust_icon = cnc_odata_td_radar_icon(OVERLAY_ROAD, 3);
	check_int((int)(cpp_icon - cpp_base), (int)(rust_icon - rust_base),
		"radar icon offset");

	cnc_odata_td_one_time();
	OverlayTypeClass::One_Time();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
