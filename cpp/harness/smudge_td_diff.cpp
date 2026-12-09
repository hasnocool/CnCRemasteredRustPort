// Differential harness for `TIBERIANDAWN/SMUDGE.CPP`.
//
// Both halves compile the same `cpp/extracted/smudge_td/smudgestub.h`; the
// left half is the shipped C++ unit, the right half the Rust translation
// linked from `libcnc_smudge_td.a`.
#include "smudge.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

extern "C" {
void cnc_smudge_pool_init(int count);
void cnc_smudge_world_reset(int game_active, int scenario_init);
void cnc_smudge_map_reset(void);
void cnc_smudge_map_dims(int x, int y, int w, int h);
void cnc_smudge_cell_set(int index, uint8_t ttype, uint8_t ticon, int8_t overlay,
                         uint8_t overlay_data, int8_t smudge, uint8_t smudge_data,
                         int8_t owner, uint8_t land);
void cnc_smudge_type_set(int slot, int width, int height, int is_bib,
                         int is_crater, const char *name);
void cnc_smudge_overlay_type_set(int slot, int is_wall, const char *name);
void *cnc_smudge_pool_alloc(void);
void cnc_smudge_pool_free(void *object);
int cnc_smudge_pool_id(const void *object);
int cnc_smudge_pool_active(void);
void *cnc_smudge_make(int type, uint32_t pos, int house);
void cnc_smudge_init(void);
bool cnc_smudge_mark(void *object, uint8_t mark);
void cnc_smudge_disown(void *object, int16_t cell);
void cnc_smudge_read_ini(char *buffer);
void cnc_smudge_write_ini(char *buffer);
int64_t cnc_smudge_shape_buffer_size(void);
int cnc_smudge_cell_snapshot(int index, void *out);
int cnc_smudge_object_snapshot(const void *object, void *out);
}

struct CellSnap {
    uint8_t TType;
    uint8_t TIcon;
    int8_t Overlay;
    uint8_t OverlayData;
    int8_t Smudge;
    uint8_t SmudgeData;
    int8_t Owner;
    uint8_t Land;
    int32_t RedrawCount;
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
        std::printf("FAIL %s: cpp=%d,%d,%d,%d,%d,%d,%d,%d,%d rust=%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
            label, left.TType, left.TIcon, left.Overlay, left.OverlayData,
            left.Smudge, left.SmudgeData, left.Owner, left.Land, left.RedrawCount,
            right.TType, right.TIcon, right.Overlay, right.OverlayData,
            right.Smudge, right.SmudgeData, right.Owner, right.Land, right.RedrawCount);
    }
}

static CellSnap cpp_cell(int index)
{
    const CellClass &cell = Map.Array[index];
    CellSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    snap.TType = cell.TType;
    snap.TIcon = cell.TIcon;
    snap.Overlay = cell.Overlay;
    snap.OverlayData = cell.OverlayData;
    snap.Smudge = cell.Smudge;
    snap.SmudgeData = cell.SmudgeData;
    snap.Owner = cell.Owner;
    snap.Land = cell.Land;
    snap.RedrawCount = cell.RedrawCount;
    return snap;
}

static CellSnap rust_cell(int index)
{
    CellSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    cnc_smudge_cell_snapshot(index, &snap);
    return snap;
}

static void cpp_reset(void)
{
    CNC_SmudgeCpp_Pool_Init();
    GameActive = true;
    ScenarioInit = 0;
    ShapeBufferSize = 65536;
    for (int i = 0; i < MAP_CELL_TOTAL; i++) {
        CellClass &cell = Map.Array[i];
        cell.TType = 255;
        cell.TIcon = 0;
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Smudge = SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Owner = HOUSE_NONE;
        cell.Land = LAND_CLEAR;
        cell.CellIndex = i;
        cell.RedrawCount = 0;
    }
}

static void rust_reset(void)
{
    cnc_smudge_pool_init(256);
    cnc_smudge_world_reset(1, 0);
}

static void reset_both(void)
{
    cpp_reset();
    rust_reset();
}

static void cpp_cell_set(int index, int smudge, int data, int owner, int land)
{
    CellClass &cell = Map.Array[index];
    cell.Smudge = (SmudgeType)smudge;
    cell.SmudgeData = (unsigned char)data;
    cell.Owner = (HousesType)owner;
    cell.Land = (LandType)land;
    cell.Overlay = OVERLAY_NONE;
    cell.OverlayData = 0;
}

static void rust_cell_set(int index, int smudge, int data, int owner, int land)
{
    cnc_smudge_cell_set(index, 255, 0, OVERLAY_NONE, 0, (int8_t)smudge,
                        (uint8_t)data, (int8_t)owner, (uint8_t)land);
}

static void set_both(int index, int smudge, int data, int owner, int land)
{
    cpp_cell_set(index, smudge, data, owner, land);
    rust_cell_set(index, smudge, data, owner, land);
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
    check_eq("fresh active", Smudges.ActiveCount, cnc_smudge_pool_active());

    void *cpp_a = new SmudgeClass();
    void *rust_a = cnc_smudge_pool_alloc();
    check_eq("alloc a id", Smudges.ID(cpp_a), cnc_smudge_pool_id(rust_a));
    check_eq("alloc a active", Smudges.ActiveCount, cnc_smudge_pool_active());
    void *cpp_b = new SmudgeClass();
    void *rust_b = cnc_smudge_pool_alloc();
    check_eq("alloc b id", Smudges.ID(cpp_b), cnc_smudge_pool_id(rust_b));
    check_eq("alloc b active", Smudges.ActiveCount, cnc_smudge_pool_active());
    delete (SmudgeClass *)cpp_a;
    cnc_smudge_pool_free(rust_a);
    delete (SmudgeClass *)cpp_b;
    cnc_smudge_pool_free(rust_b);
    check_eq("freed active", Smudges.ActiveCount, cnc_smudge_pool_active());

    void *cpp_c = new SmudgeClass();
    void *rust_c = cnc_smudge_pool_alloc();
    SmudgeClass::Init();
    cnc_smudge_init();
    check_eq("init active", Smudges.ActiveCount, cnc_smudge_pool_active());
    check_eq("init slot", Smudges.ID(cpp_c), cnc_smudge_pool_id(rust_c));

    // A crater writes the cell and deletes itself.
    reset_both();
    set_both(10 + 5 * MAP_CELL_W, SMUDGE_NONE, 0, HOUSE_NONE, LAND_CLEAR);
    new SmudgeClass(SMUDGE_CRATER1, Cell_Coord((CELL)(10 + 5 * MAP_CELL_W)));
    cnc_smudge_make(SMUDGE_CRATER1, Cell_Coord((CELL)(10 + 5 * MAP_CELL_W)), HOUSE_NONE);
    check_same("crater cell", cpp_cell(10 + 5 * MAP_CELL_W),
               rust_cell(10 + 5 * MAP_CELL_W));
    check_eq("crater active", Smudges.ActiveCount, cnc_smudge_pool_active());

    // A 4x2 bib owns its eight cells.
    reset_both();
    for (int h = 0; h < 2; h++) for (int w = 0; w < 4; w++) {
        set_both(20 + 6 * MAP_CELL_W + w + h * MAP_CELL_W, SMUDGE_NONE, 0,
                 HOUSE_NONE, LAND_CLEAR);
    }
    new SmudgeClass(SMUDGE_BIB1, Cell_Coord((CELL)(20 + 6 * MAP_CELL_W)), HOUSE_GOOD);
    cnc_smudge_make(SMUDGE_BIB1, Cell_Coord((CELL)(20 + 6 * MAP_CELL_W)), HOUSE_GOOD);
    check_cells("bib cells", 20 + 6 * MAP_CELL_W, 8);
    check_eq("bib active", Smudges.ActiveCount, cnc_smudge_pool_active());

    // Disown removes the bib cells.
    SmudgeClass *cpp_d = new SmudgeClass(SMUDGE_BIB1, -1);
    void *rust_d = cnc_smudge_make(SMUDGE_BIB1, (uint32_t)-1, HOUSE_NONE);
    cpp_d->Disown((CELL)(20 + 6 * MAP_CELL_W));
    cnc_smudge_disown(rust_d, (int16_t)(20 + 6 * MAP_CELL_W));
    check_cells("disown cells", 20 + 6 * MAP_CELL_W, 8);

    // INI read.
    reset_both();
    static char cpp_ini[70000];
    static char rust_ini[70000];
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::strcpy(cpp_ini, "[SMUDGE]\r\n010=CR1,266,0\r\n");
    std::memcpy(rust_ini, cpp_ini, std::strlen(cpp_ini) + 1);
    SmudgeClass::Read_INI(cpp_ini);
    cnc_smudge_read_ini(rust_ini);
    check_same("read cell", cpp_cell(266), rust_cell(266));
    check_eq("read active", Smudges.ActiveCount, cnc_smudge_pool_active());

    // INI write round trip.
    reset_both();
    set_both(100, SMUDGE_CRATER1, 0, HOUSE_NONE, LAND_CLEAR);
    set_both(101, SMUDGE_SCORCH1, 0, HOUSE_NONE, LAND_CLEAR);
    set_both(102, SMUDGE_BIB1, 3, HOUSE_GOOD, LAND_CLEAR);
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    SmudgeClass::Write_INI(cpp_ini);
    cnc_smudge_write_ini(rust_ini);
    check_eq("ini length", (long long)std::strlen(cpp_ini),
             (long long)std::strlen(rust_ini));
    check_eq("ini equal", (long long)(std::strcmp(cpp_ini, rust_ini) == 0), 1);

    // Mark-up on a limbo object is false.
    reset_both();
    SmudgeClass *cpp_e = new SmudgeClass(SMUDGE_SCORCH1, -1);
    void *rust_e = cnc_smudge_make(SMUDGE_SCORCH1, (uint32_t)-1, HOUSE_NONE);
    check_eq("mark up", cpp_e->Mark(MARK_UP), cnc_smudge_mark(rust_e, MARK_UP));

    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
