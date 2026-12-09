// Differential harness for `TIBERIANDAWN/TEMPLATE.CPP`.
//
// Both halves compile the same `cpp/extracted/template_td/templatestub.h`; the
// left half is the shipped C++ unit, the right half the Rust translation
// linked from `libcnc_template_td.a`.
#include "template.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

extern "C" {
void cnc_template_pool_init(int count);
void cnc_template_world_reset(int game_active, int scenario_init);
void cnc_template_map_reset(void);
void cnc_template_map_dims(int x, int y, int w, int h);
void cnc_template_cell_set(int index, uint8_t ttype, uint8_t ticon, int8_t overlay,
                           uint8_t overlay_data, int8_t smudge, uint8_t smudge_data,
                           uint8_t land, int32_t redraw, int32_t recalc);
void cnc_template_type_set(int slot, int width, int height, uint8_t land,
                           const char *name);
int cnc_template_type_width(int slot);
int cnc_template_type_height(int slot);
int cnc_template_type_land(int slot);
const char *cnc_template_type_name(int slot);
void *cnc_template_pool_alloc(void);
void cnc_template_pool_free(void *object);
int cnc_template_pool_id(const void *object);
int cnc_template_pool_active(void);
void *cnc_template_make(int type, int16_t pos);
void cnc_template_init(void);
bool cnc_template_mark(void *object, uint8_t mark);
void cnc_template_force_down(void *object, uint32_t coord);
uint16_t cnc_template_as_target(const void *object);
void cnc_template_read_ini(char *buffer);
void cnc_template_write_ini(char *buffer);
int64_t cnc_template_shape_buffer_size(void);
int cnc_template_cell_snapshot(int index, void *out);
int cnc_template_object_snapshot(const void *object, void *out);
}

struct CellSnap {
    uint8_t TType;
    uint8_t TIcon;
    int8_t Overlay;
    uint8_t OverlayData;
    int8_t Smudge;
    uint8_t SmudgeData;
    uint8_t Land;
    int32_t RedrawCount;
    int32_t RecalcCount;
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
            label, left.TType, left.TIcon, left.Overlay, left.OverlayData,
            left.Smudge, left.SmudgeData, left.Land, left.RedrawCount,
            left.RecalcCount,
            right.TType, right.TIcon, right.Overlay, right.OverlayData,
            right.Smudge, right.SmudgeData, right.Land, right.RedrawCount,
            right.RecalcCount);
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
    snap.TType = cell.TType;
    snap.TIcon = cell.TIcon;
    snap.Overlay = cell.Overlay;
    snap.OverlayData = cell.OverlayData;
    snap.Smudge = cell.Smudge;
    snap.SmudgeData = cell.SmudgeData;
    snap.Land = cell.Land;
    snap.RedrawCount = cell.RedrawCount;
    snap.RecalcCount = cell.RecalcCount;
    return snap;
}

static CellSnap rust_cell(int index)
{
    CellSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    cnc_template_cell_snapshot(index, &snap);
    return snap;
}

static ObjectSnap cpp_object(const TemplateClass *object)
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
    snap.ClassType = (int)(TemplateType)(*object);
    return snap;
}

static ObjectSnap rust_object(const void *object)
{
    ObjectSnap snap;
    std::memset(&snap, 0, sizeof(snap));
    cnc_template_object_snapshot(object, &snap);
    return snap;
}

static void cpp_reset(void)
{
    CNC_TemplateCpp_Pool_Init();
    GameActive = true;
    ScenarioInit = 0;
    ShapeBufferSize = 65536;
    for (int i = 0; i < MAP_CELL_TOTAL; i++) {
        CellClass &cell = Map.Array[i];
        cell.TType = TEMPLATE_NONE;
        cell.TIcon = 0;
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Smudge = SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Land = LAND_CLEAR;
        cell.CellIndex = i;
        cell.RedrawCount = 0;
        cell.RecalcCount = 0;
    }
}

static void rust_reset(void)
{
    cnc_template_pool_init(256);
    cnc_template_world_reset(1, 0);
}

static void reset_both(void)
{
    cpp_reset();
    rust_reset();
}

static void cpp_cell_set(int index, int ttype, int ticon, int land)
{
    CellClass &cell = Map.Array[index];
    cell.TType = (TemplateType)ttype;
    cell.TIcon = (unsigned char)ticon;
    cell.Land = (LandType)land;
    cell.Overlay = OVERLAY_NONE;
    cell.OverlayData = 0;
    cell.Smudge = SMUDGE_NONE;
    cell.SmudgeData = 0;
}

static void rust_cell_set(int index, int ttype, int ticon, int land)
{
    cnc_template_cell_set(index, (uint8_t)ttype, (uint8_t)ticon, OVERLAY_NONE, 0,
                          SMUDGE_NONE, 0, (uint8_t)land, 0, 0);
}

static void set_both(int index, int ttype, int ticon, int land)
{
    cpp_cell_set(index, ttype, ticon, land);
    rust_cell_set(index, ttype, ticon, land);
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
             cnc_template_shape_buffer_size());
    check_eq("fresh active", Templates.ActiveCount, cnc_template_pool_active());

    // The thirty-two shipped records.
    Template_Type_Pool_Init();
    for (int i = 0; i < TEMPLATE_TYPE_CAP; i++) {
        const TemplateTypeClass &type = TemplateTypeRecords[i];
        check_eq("type width", type.Width, cnc_template_type_width(i));
        check_eq("type height", type.Height, cnc_template_type_height(i));
        check_eq("type land", type.Land, cnc_template_type_land(i));
        check_eq("type name", std::strcmp(type.IniName,
                                          cnc_template_type_name(i)) == 0, 1);
    }

    // Pool allocation and init.
    void *cpp_a = new TemplateClass();
    void *rust_a = cnc_template_pool_alloc();
    check_eq("alloc a id", Templates.ID(cpp_a), cnc_template_pool_id(rust_a));
    check_eq("alloc a active", Templates.ActiveCount, cnc_template_pool_active());
    void *cpp_b = new TemplateClass();
    void *rust_b = cnc_template_pool_alloc();
    check_eq("alloc b id", Templates.ID(cpp_b), cnc_template_pool_id(rust_b));
    check_eq("alloc b active", Templates.ActiveCount, cnc_template_pool_active());
    delete (TemplateClass *)cpp_a;
    cnc_template_pool_free(rust_a);
    delete (TemplateClass *)cpp_b;
    cnc_template_pool_free(rust_b);
    check_eq("freed active", Templates.ActiveCount, cnc_template_pool_active());

    TemplateClass::Init();
    cnc_template_init();
    check_eq("init active", Templates.ActiveCount, cnc_template_pool_active());

    // A water template writes its cell and deletes itself.
    reset_both();
    set_both(10 + 5 * MAP_CELL_W, TEMPLATE_NONE, 0, LAND_CLEAR);
    new TemplateClass(TEMPLATE_WATER, (CELL)(10 + 5 * MAP_CELL_W));
    cnc_template_make(TEMPLATE_WATER, (int16_t)(10 + 5 * MAP_CELL_W));
    check_same("water cell", cpp_cell(10 + 5 * MAP_CELL_W),
               rust_cell(10 + 5 * MAP_CELL_W));
    check_eq("water active", Templates.ActiveCount, cnc_template_pool_active());

    // CLEAR1 clears an existing template cell.
    reset_both();
    set_both(10 + 5 * MAP_CELL_W, TEMPLATE_WATER, 0, LAND_ROCK);
    new TemplateClass(TEMPLATE_CLEAR1, (CELL)(10 + 5 * MAP_CELL_W));
    cnc_template_make(TEMPLATE_CLEAR1, (int16_t)(10 + 5 * MAP_CELL_W));
    check_same("clear cell", cpp_cell(10 + 5 * MAP_CELL_W),
               rust_cell(10 + 5 * MAP_CELL_W));

    // A forced lift takes the cell up again.
    reset_both();
    set_both(10 + 5 * MAP_CELL_W, TEMPLATE_WATER, 0, LAND_ROCK);
    TemplateClass *cpp_lift = new TemplateClass(TEMPLATE_WATER, -1);
    void *rust_lift = cnc_template_make(TEMPLATE_WATER, -1);
    cpp_lift->Coord = Cell_Coord((CELL)(10 + 5 * MAP_CELL_W));
    cpp_lift->IsInLimbo = false;
    cpp_lift->IsDown = true;
    cnc_template_force_down(rust_lift, Cell_Coord((CELL)(10 + 5 * MAP_CELL_W)));
    check_eq("lift return", cpp_lift->Mark(MARK_UP),
             cnc_template_mark(rust_lift, MARK_UP));
    check_same("lift cell", cpp_cell(10 + 5 * MAP_CELL_W),
               rust_cell(10 + 5 * MAP_CELL_W));
    delete cpp_lift;
    cnc_template_pool_free(rust_lift);

    // As_Target encodes KIND_TEMPLATE and the pool index.
    reset_both();
    TemplateClass *cpp_target = new TemplateClass(TEMPLATE_WATER, -1);
    void *rust_target = cnc_template_make(TEMPLATE_WATER, -1);
    check_eq("target id", Templates.ID(cpp_target), cnc_template_pool_id(rust_target));
    check_eq("target value", cpp_target->As_Target(),
             cnc_template_as_target(rust_target));
    check_same_object("target object", cpp_object(cpp_target),
                      rust_object(rust_target));
    delete cpp_target;
    cnc_template_pool_free(rust_target);

    // A synthetic 2x1 type walks the Mark footprint.
    reset_both();
    TemplateTypeClass &wide = TemplateTypeRecords[3];
    wide.Type = (TemplateType)3;
    wide.Width = 2;
    wide.Height = 1;
    wide.Land = LAND_CLEAR;
    wide.ImageData = &TemplateIconSetData;
    wide.Set_Name("TEST");
    cnc_template_type_set(3, 2, 1, LAND_CLEAR, "TEST");
    set_both(300, TEMPLATE_NONE, 0, LAND_CLEAR);
    set_both(301, TEMPLATE_NONE, 0, LAND_CLEAR);
    set_both(302, TEMPLATE_NONE, 0, LAND_CLEAR);
    new TemplateClass((TemplateType)3, (CELL)300);
    cnc_template_make(3, 300);
    check_cells("wide cells", 300, 3);

    // INI write: only first icons are written.
    reset_both();
    set_both(100, TEMPLATE_WATER, 0, LAND_ROCK);
    set_both(101, TEMPLATE_WATER, 1, LAND_ROCK);
    set_both(102, TEMPLATE_NONE, 0, LAND_CLEAR);
    static char cpp_ini[70000];
    static char rust_ini[70000];
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    TemplateClass::Write_INI(cpp_ini);
    cnc_template_write_ini(rust_ini);
    check_eq("ini length", (long long)std::strlen(cpp_ini),
             (long long)std::strlen(rust_ini));
    check_eq("ini equal", (long long)(std::strcmp(cpp_ini, rust_ini) == 0), 1);

    // INI read places the named template.
    reset_both();
    std::memset(cpp_ini, 0, sizeof(cpp_ini));
    std::memset(rust_ini, 0, sizeof(rust_ini));
    std::strcpy(cpp_ini, "[TEMPLATE]\r\n266=WATER,266,0\r\n");
    std::memcpy(rust_ini, cpp_ini, std::strlen(cpp_ini) + 1);
    TemplateClass::Read_INI(cpp_ini);
    cnc_template_read_ini(rust_ini);
    check_same("read cell", cpp_cell(266), rust_cell(266));
    check_eq("read active", Templates.ActiveCount, cnc_template_pool_active());

    // Out-of-radar cells are skipped.
    reset_both();
    Map.MapCellWidth = 10;
    Map.MapCellHeight = 10;
    cnc_template_map_dims(0, 0, 10, 10);
    set_both(50, TEMPLATE_NONE, 0, LAND_CLEAR);
    new TemplateClass(TEMPLATE_WATER, (CELL)50);
    cnc_template_make(TEMPLATE_WATER, 50);
    check_same("radar cell", cpp_cell(50), rust_cell(50));

    // An inactive game leaves the template in limbo.
    reset_both();
    GameActive = false;
    cnc_template_world_reset(0, 0);
    set_both(10 + 5 * MAP_CELL_W, TEMPLATE_NONE, 0, LAND_CLEAR);
    TemplateClass *cpp_limbo = new TemplateClass(TEMPLATE_WATER,
                                                 (CELL)(10 + 5 * MAP_CELL_W));
    void *rust_limbo = cnc_template_make(TEMPLATE_WATER,
                                         (int16_t)(10 + 5 * MAP_CELL_W));
    check_same("inactive cell", cpp_cell(10 + 5 * MAP_CELL_W),
               rust_cell(10 + 5 * MAP_CELL_W));
    check_eq("inactive active", Templates.ActiveCount, cnc_template_pool_active());
    check_same_object("inactive object", cpp_object(cpp_limbo),
                      rust_object(rust_limbo));
    delete cpp_limbo;
    cnc_template_pool_free(rust_limbo);

    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
