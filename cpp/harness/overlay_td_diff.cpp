// Differential harness for `TIBERIANDAWN/OVERLAY.CPP`.
//
// Both halves compile the same `cpp/extracted/overlay_td/overlaystub.h`; the
// left half is the shipped C++ unit, the right half the Rust translation
// linked from `libcnc_overlay_td.a`.
#include "overlay.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

extern "C" {
void cnc_overlay_pool_init(int count);
void cnc_overlay_world_reset(int game_active, int scenario_init);
void cnc_overlay_game_type(int8_t game_to_play);
void cnc_overlay_special_gross(int gross);
int cnc_overlay_crate_count(void);
void cnc_overlay_map_reset(void);
void cnc_overlay_map_dims(int x, int y, int w, int h);
void cnc_overlay_cell_set(int index, int8_t overlay, uint8_t overlay_data,
                          int8_t owner, int8_t smudge, uint8_t smudge_data,
                          int8_t land, int32_t redraw, int32_t recalc,
                          int32_t wall, int32_t tiberium, int32_t concrete);
const char *cnc_overlay_type_name(int slot);
int cnc_overlay_type_land(int slot);
int cnc_overlay_type_is_wall(int slot);
int cnc_overlay_type_is_crate(int slot);
int cnc_overlay_type_is_crushable(int slot);
void *cnc_overlay_pool_alloc(void);
void cnc_overlay_pool_free(void *object);
int cnc_overlay_pool_id(const void *object);
int cnc_overlay_pool_active(void);
void *cnc_overlay_make(int type, int16_t pos, int8_t house);
void cnc_overlay_init(void);
bool cnc_overlay_mark(void *object, uint8_t mark);
void cnc_overlay_read_ini(char *buffer);
void cnc_overlay_write_ini(char *buffer);
int64_t cnc_overlay_shape_buffer_size(void);
int cnc_overlay_cell_snapshot(int index, void *out);
int cnc_overlay_object_snapshot(const void *object, void *out);
}

struct CellSnap {
    int8_t Overlay;
    uint8_t OverlayData;
    int8_t Owner;
    int8_t Land;
    int32_t RedrawCount;
    int32_t RecalcCount;
    int32_t WallUpdateCount;
    int32_t TiberiumAdjustCount;
    int32_t ConcreteCalcCount;
};

struct ObjectSnap {
    uint32_t Coord;
    uint32_t IsActive;
    uint32_t IsRecentlyCreated;
    uint32_t IsDown;
    uint32_t IsToDisplay;
    uint32_t IsInLimbo;
    uint32_t IsSelected;
    int16_t Strength;
    int32_t ClassType;
};

static int checks = 0;
static int failures = 0;

static void check_eq(const char *label, long long left, long long right)
{
    checks++;
    if (left != right) {
        failures++;
        std::printf("FAIL %s: cpp=%lld rust=%lld\n", label, left, right);
    }
}

static void check_same(const char *label, const CellSnap &left, const CellSnap &right)
{
    checks++;
    if (std::memcmp(&left, &right, sizeof(CellSnap)) != 0) {
        failures++;
        std::printf("FAIL %s: cpp=%d,%d,%d,%d,%d,%d,%d,%d,%d "
                    "rust=%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
            label, left.Overlay, left.OverlayData, left.Owner, left.Land,
            left.RedrawCount, left.RecalcCount, left.WallUpdateCount,
            left.TiberiumAdjustCount, left.ConcreteCalcCount,
            right.Overlay, right.OverlayData, right.Owner, right.Land,
            right.RedrawCount, right.RecalcCount, right.WallUpdateCount,
            right.TiberiumAdjustCount, right.ConcreteCalcCount);
    }
}

static void check_same_object(const char *label, const ObjectSnap &left,
                              const ObjectSnap &right)
{
    checks++;
    if (std::memcmp(&left, &right, sizeof(ObjectSnap)) != 0) {
        failures++;
        std::printf("FAIL %s: cpp=%u,%u,%u,%u,%u,%u,%u,%d,%d "
                    "rust=%u,%u,%u,%u,%u,%u,%u,%d,%d\n",
            label, left.Coord, left.IsActive, left.IsRecentlyCreated, left.IsDown,
            left.IsToDisplay, left.IsInLimbo, left.IsSelected, left.Strength,
            left.ClassType,
            right.Coord, right.IsActive, right.IsRecentlyCreated, right.IsDown,
            right.IsToDisplay, right.IsInLimbo, right.IsSelected, right.Strength,
            right.ClassType);
    }
}

static CellSnap cpp_cell(int index)
{
    const CellClass &cell = Map.Array[index];
    CellSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    snap.Overlay = cell.Overlay;
    snap.OverlayData = cell.OverlayData;
    snap.Owner = cell.Owner;
    snap.Land = cell.Land;
    snap.RedrawCount = cell.RedrawCount;
    snap.RecalcCount = cell.RecalcCount;
    snap.WallUpdateCount = cell.WallUpdateCount;
    snap.TiberiumAdjustCount = cell.TiberiumAdjustCount;
    snap.ConcreteCalcCount = cell.ConcreteCalcCount;
    return snap;
}

static CellSnap rust_cell(int index)
{
    CellSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    cnc_overlay_cell_snapshot(index, &snap);
    return snap;
}

static ObjectSnap cpp_object(const OverlayClass *object)
{
    ObjectSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    if (!object) return snap;
    snap.Coord = object->Coord;
    snap.IsActive = object->IsActive;
    snap.IsRecentlyCreated = object->IsRecentlyCreated;
    snap.IsDown = object->IsDown;
    snap.IsToDisplay = object->IsToDisplay;
    snap.IsInLimbo = object->IsInLimbo;
    snap.IsSelected = object->IsSelected;
    snap.Strength = object->Strength;
    snap.ClassType = (int)(OverlayType)(*object);
    return snap;
}

static ObjectSnap rust_object(const void *object)
{
    ObjectSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    cnc_overlay_object_snapshot(object, &snap);
    return snap;
}

static void cpp_reset(void)
{
    CNC_OverlayCpp_Pool_Init();
    GameActive = true;
    ScenarioInit = 0;
    ShapeBufferSize = 65536;
    GameToPlay = GAME_NORMAL;
    Special.IsGross = false;
    CrateCount = 0;
    for (int i = 0; i < MAP_CELL_TOTAL; i++) {
        CellClass &cell = Map.Array[i];
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Owner = HOUSE_NONE;
        cell.Smudge = SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Land = LAND_CLEAR;
        cell.CellIndex = i;
        cell.RedrawCount = 0;
        cell.RecalcCount = 0;
        cell.WallUpdateCount = 0;
        cell.TiberiumAdjustCount = 0;
        cell.ConcreteCalcCount = 0;
    }
}

static void rust_reset(void)
{
    cnc_overlay_pool_init(OVERLAY_MAX);
    cnc_overlay_world_reset(1, 0);
    cnc_overlay_game_type(GAME_NORMAL);
    cnc_overlay_special_gross(0);
}

static void reset_both(void)
{
    cpp_reset();
    rust_reset();
}

static void cpp_cell_set(int index, int overlay, int data, int owner, int land)
{
    CellClass &cell = Map.Array[index];
    cell.Overlay = (OverlayType)overlay;
    cell.OverlayData = (unsigned char)data;
    cell.Owner = (HousesType)owner;
    cell.Land = (LandType)land;
    cell.Smudge = SMUDGE_NONE;
    cell.SmudgeData = 0;
}

static void rust_cell_set(int index, int overlay, int data, int owner, int land)
{
    cnc_overlay_cell_set(index, (int8_t)overlay, (uint8_t)data, (int8_t)owner,
                         SMUDGE_NONE, 0, (int8_t)land, 0, 0, 0, 0, 0);
}

static void set_both(int index, int overlay, int data, int owner, int land)
{
    cpp_cell_set(index, overlay, data, owner, land);
    rust_cell_set(index, overlay, data, owner, land);
}

static void check_cells(const char *label, int first, int count)
{
    for (int i = 0; i < count; i++) {
        check_same(label, cpp_cell(first + i), rust_cell(first + i));
    }
}

int main()
{
    reset_both();
    check_eq("shape buffer", (long long)ShapeBufferSize,
             cnc_overlay_shape_buffer_size());
    check_eq("fresh active", Overlays.ActiveCount, cnc_overlay_pool_active());
    check_eq("transitory capacity", Overlays.TotalCount, 1);

    // The thirty shipped records.
    Overlay_Type_Pool_Init();
    for (int i = 0; i < OVERLAY_COUNT; i++) {
        const OverlayTypeClass &type = OverlayTypeRecords[i];
        check_eq("type name", std::strcmp(type.IniName,
                                          cnc_overlay_type_name(i)) == 0, 1);
        check_eq("type land", type.Land, cnc_overlay_type_land(i));
        check_eq("type wall", type.IsWall, cnc_overlay_type_is_wall(i));
        check_eq("type crate", type.IsCrate, cnc_overlay_type_is_crate(i));
        check_eq("type crush", type.IsCrushable,
                 cnc_overlay_type_is_crushable(i));
    }

    // The pool holds one object.
    void *cpp_a = OverlayClass::operator new(sizeof(OverlayClass));
    void *rust_a = cnc_overlay_pool_alloc();
    void *cpp_b = OverlayClass::operator new(sizeof(OverlayClass));
    void *rust_b = cnc_overlay_pool_alloc();
    check_eq("alloc a", cpp_a != 0, rust_a != 0);
    check_eq("alloc b", cpp_b != 0, rust_b != 0);
    check_eq("alloc active", Overlays.ActiveCount, cnc_overlay_pool_active());
    OverlayClass::operator delete(cpp_a);
    cnc_overlay_pool_free(rust_a);
    Overlays.Free_All();
    check_eq("freed active", Overlays.ActiveCount, cnc_overlay_pool_active());

    OverlayClass::Init();
    cnc_overlay_init();
    check_eq("init active", Overlays.ActiveCount, cnc_overlay_pool_active());

    // A road writes its cell.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_ROAD, (CELL)650);
    cnc_overlay_make(OVERLAY_ROAD, 650, HOUSE_NONE);
    check_same("road cell", cpp_cell(650), rust_cell(650));
    check_eq("road active", Overlays.ActiveCount, cnc_overlay_pool_active());

    // A second road stage completes the piece.
    reset_both();
    set_both(650, OVERLAY_ROAD, 0, HOUSE_NONE, LAND_ROAD);
    new OverlayClass(OVERLAY_ROAD, (CELL)650);
    cnc_overlay_make(OVERLAY_ROAD, 650, HOUSE_NONE);
    check_same("road2 cell", cpp_cell(650), rust_cell(650));

    // A wall claims its cell and its owner.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650, HOUSE_GOOD);
    cnc_overlay_make(OVERLAY_SANDBAG_WALL, 650, HOUSE_GOOD);
    check_same("wall cell", cpp_cell(650), rust_cell(650));

    // A wall on rock is refused.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_ROCK);
    new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650);
    cnc_overlay_make(OVERLAY_SANDBAG_WALL, 650, HOUSE_NONE);
    check_same("wall rock cell", cpp_cell(650), rust_cell(650));
    check_eq("wall rock active", Overlays.ActiveCount, cnc_overlay_pool_active());

    // A wall on a flag spot is refused.
    reset_both();
    set_both(650, OVERLAY_FLAG_SPOT, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_SANDBAG_WALL, (CELL)650);
    cnc_overlay_make(OVERLAY_SANDBAG_WALL, 650, HOUSE_NONE);
    check_same("wall flag cell", cpp_cell(650), rust_cell(650));

    // A crate counts itself.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_WOOD_CRATE, (CELL)650);
    cnc_overlay_make(OVERLAY_WOOD_CRATE, 650, HOUSE_NONE);
    check_same("crate cell", cpp_cell(650), rust_cell(650));
    check_eq("crate count", CrateCount, cnc_overlay_crate_count());

    // A squish is hidden unless the gross flag is set.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_SQUISH, (CELL)650);
    cnc_overlay_make(OVERLAY_SQUISH, 650, HOUSE_NONE);
    check_same("squish cell", cpp_cell(650), rust_cell(650));

    // Tiberium steps the overlay data.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_TIBERIUM1, (CELL)650);
    cnc_overlay_make(OVERLAY_TIBERIUM1, 650, HOUSE_NONE);
    check_same("tiberium cell", cpp_cell(650), rust_cell(650));

    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    set_both(651, OVERLAY_TIBERIUM1, 0, HOUSE_NONE, LAND_TIBERIUM);
    new OverlayClass(OVERLAY_TIBERIUM1, (CELL)650);
    cnc_overlay_make(OVERLAY_TIBERIUM1, 650, HOUSE_NONE);
    check_same("tiberium2 cell", cpp_cell(650), rust_cell(650));

    // Concrete writes its cell and recalculates the neighbours.
    reset_both();
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    set_both(651, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new OverlayClass(OVERLAY_CONCRETE, (CELL)650);
    cnc_overlay_make(OVERLAY_CONCRETE, 650, HOUSE_NONE);
    check_same("concrete cell", cpp_cell(650), rust_cell(650));
    check_same("concrete east", cpp_cell(651), rust_cell(651));
    check_same("concrete west", cpp_cell(649), rust_cell(649));
    check_same("concrete north", cpp_cell(522), rust_cell(522));
    check_same("concrete south", cpp_cell(778), rust_cell(778));

    // An inactive game leaves the overlay in limbo.
    reset_both();
    GameActive = false;
    cnc_overlay_world_reset(0, 0);
    set_both(650, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    OverlayClass *cpp_limbo = new OverlayClass(OVERLAY_CONCRETE, (CELL)650);
    void *rust_limbo = cnc_overlay_make(OVERLAY_CONCRETE, 650, HOUSE_NONE);
    check_same("inactive cell", cpp_cell(650), rust_cell(650));
    check_eq("inactive active", Overlays.ActiveCount, cnc_overlay_pool_active());
    check_same_object("inactive object", cpp_object(cpp_limbo),
                      rust_object(rust_limbo));
    delete cpp_limbo;
    cnc_overlay_pool_free(rust_limbo);

    // INI read places the named overlay.
    reset_both();
    static char cpp_ini[70000];
    static char rust_ini[70000];
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    std::strcpy(cpp_ini, "[OVERLAY]\r\n266=CONC\r\n");
    std::memcpy(rust_ini, cpp_ini, std::strlen(cpp_ini) + 1);
    OverlayClass::Read_INI(cpp_ini);
    cnc_overlay_read_ini(rust_ini);
    check_same("read cell", cpp_cell(266), rust_cell(266));
    check_eq("read active", Overlays.ActiveCount, cnc_overlay_pool_active());

    // A crate is skipped in multiplayer.
    reset_both();
    GameToPlay = GAME_GLYPHX_MULTIPLAYER;
    cnc_overlay_game_type(GAME_GLYPHX_MULTIPLAYER);
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    std::strcpy(cpp_ini, "[OVERLAY]\r\n266=WCRATE\r\n");
    std::memcpy(rust_ini, cpp_ini, std::strlen(cpp_ini) + 1);
    OverlayClass::Read_INI(cpp_ini);
    cnc_overlay_read_ini(rust_ini);
    check_same("read crate cell", cpp_cell(266), rust_cell(266));

    // A map-edge entry is skipped.
    reset_both();
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    std::strcpy(cpp_ini, "[OVERLAY]\r\n10=CONC\r\n");
    std::memcpy(rust_ini, cpp_ini, std::strlen(cpp_ini) + 1);
    OverlayClass::Read_INI(cpp_ini);
    cnc_overlay_read_ini(rust_ini);
    check_same("read edge cell", cpp_cell(10), rust_cell(10));

    // INI write covers every non-empty cell.
    reset_both();
    set_both(100, OVERLAY_CONCRETE, 0, HOUSE_NONE, LAND_ROAD);
    set_both(101, OVERLAY_ROAD, 0, HOUSE_NONE, LAND_ROAD);
    set_both(102, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    OverlayClass::Write_INI(cpp_ini);
    cnc_overlay_write_ini(rust_ini);
    check_eq("ini length", (long long)std::strlen(cpp_ini),
             (long long)std::strlen(rust_ini));
    check_eq("ini equal", (long long)(std::strcmp(cpp_ini, rust_ini) == 0), 1);

    // Mark up on a limbo object is false.
    reset_both();
    OverlayClass *cpp_up = new OverlayClass(OVERLAY_CONCRETE, -1);
    void *rust_up = cnc_overlay_make(OVERLAY_CONCRETE, -1, HOUSE_NONE);
    check_eq("mark up", cpp_up->Mark(MARK_UP),
             cnc_overlay_mark(rust_up, MARK_UP));
    delete cpp_up;
    cnc_overlay_pool_free(rust_up);

    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
