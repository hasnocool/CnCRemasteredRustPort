// Differential test: TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/getshape_w32_td -isystem cpp/win32shim \
//   cpp/harness/getshape_w32_td_diff.cpp cpp/extracted/getshape_w32_td/getshape.cpp \
//   rust/target/release/libcnc_getshape_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_getshape_w32_td_diff
#include <cstdio>
#include <cstring>
#include "getshape_w32_td.h"
extern "C" {
int cnc_getshape_w32_td_get_shape_size(void const *);
int cnc_getshape_w32_td_get_shape_uncomp_size(void const *);
WORD cnc_getshape_w32_td_get_shape_data(void const *, WORD);
int cnc_getshape_w32_td_extract_shape_count(void const *);
void *cnc_getshape_w32_td_extract_shape(void const *, int);
int cnc_getshape_w32_td_get_shape_width(void const *);
int cnc_getshape_w32_td_get_shape_height(void const *);
int cnc_getshape_w32_td_set_shape_height(void const *, WORD);
int cnc_getshape_w32_td_restore_shape_height(void *);
int cnc_getshape_w32_td_get_shape_original_height(void const *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void fill_shape(Shape_Type *s) {
    std::memset(s, 0, sizeof(Shape_Type));
    s->ShapeType = 2;
    s->Height = 24;
    s->Width = 40;
    s->OriginalHeight = 30;
    s->ShapeSize = 1234;
    s->DataLength = 1000;
}
int main() {
    char buf[256];
    Shape_Type shp;
    fill_shape(&shp);
    // C++ reads.
    std::snprintf(buf, sizeof buf, "cpp size=%d uncomp=%d w=%d h=%d orig=%d", Get_Shape_Size(&shp), Get_Shape_Uncomp_Size(&shp), Get_Shape_Width(&shp), Get_Shape_Height(&shp), Get_Shape_Original_Height(&shp));
    CHECK(Get_Shape_Size(&shp) == 1234 && Get_Shape_Uncomp_Size(&shp) == 1000 && Get_Shape_Width(&shp) == 40 && Get_Shape_Height(&shp) == 24 && Get_Shape_Original_Height(&shp) == 30, buf);
    CHECK(Get_Shape_Size(nullptr) == 0, "cpp null size 0");
    // Rust reads on the same buffer.
    CHECK(cnc_getshape_w32_td_get_shape_size(&shp) == 1234 && cnc_getshape_w32_td_get_shape_uncomp_size(&shp) == 1000 && cnc_getshape_w32_td_get_shape_width(&shp) == 40 && cnc_getshape_w32_td_get_shape_height(&shp) == 24 && cnc_getshape_w32_td_get_shape_original_height(&shp) == 30, "rs header reads");
    CHECK(cnc_getshape_w32_td_get_shape_size(nullptr) == 0, "rs null size 0");

    // Set/Restore height: C++ then Rust on fresh copies.
    Shape_Type s1, s2;
    fill_shape(&s1);
    fill_shape(&s2);
    int cpp_old = Set_Shape_Height(&s1, 10);
    int cpp_now = Get_Shape_Height(&s1);
    int cpp_restored_old = Restore_Shape_Height(&s1);
    int cpp_restored = Get_Shape_Height(&s1);
    int rs_old = cnc_getshape_w32_td_set_shape_height(&s2, 10);
    int rs_now = cnc_getshape_w32_td_get_shape_height(&s2);
    int rs_restored_old = cnc_getshape_w32_td_restore_shape_height(&s2);
    int rs_restored = cnc_getshape_w32_td_get_shape_height(&s2);
    std::snprintf(buf, sizeof buf, "set/restore cpp(%d,%d,%d,%d) rs(%d,%d,%d,%d)", cpp_old, cpp_now, cpp_restored_old, cpp_restored, rs_old, rs_now, rs_restored_old, rs_restored);
    CHECK(cpp_old == 24 && cpp_now == 10 && cpp_restored_old == 10 && cpp_restored == 30, buf);
    CHECK(rs_old == cpp_old && rs_now == cpp_now && rs_restored_old == cpp_restored_old && rs_restored == cpp_restored, buf);

    // Get_Shape_Data: words before the header.
    static unsigned short backing[32];
    std::memset(backing, 0, sizeof backing);
    backing[2] = 0x2222;
    backing[3] = 0x1111;
    Shape_Type *sp = (Shape_Type *)(backing + 4);
    sp->ShapeSize = 77;
    CHECK(Get_Shape_Data(sp, 0) == 0x1111 && Get_Shape_Data(sp, 1) == 0x2222, "cpp shape data words");
    CHECK(cnc_getshape_w32_td_get_shape_data(sp, 0) == 0x1111 && cnc_getshape_w32_td_get_shape_data(sp, 1) == 0x2222, "rs shape data words");
    CHECK(Get_Shape_Size(sp) == 77 && cnc_getshape_w32_td_get_shape_size(sp) == 77, "shape size in backing");

    // Shape block: count + offsets + bounds.
    static unsigned char block[128];
    std::memset(block, 0, sizeof block);
    ShapeBlock_Type *bp = (ShapeBlock_Type *)block;
    bp->NumShapes = 3;
    bp->Offsets[0] = 0;
    bp->Offsets[1] = 16;
    bp->Offsets[2] = 32;
    CHECK(Extract_Shape_Count(bp) == 3 && cnc_getshape_w32_td_extract_shape_count(bp) == 3, "block count both");
    CHECK(Extract_Shape(bp, 0) == (void *)(block + 2), "cpp Extract_Shape 0");
    CHECK(Extract_Shape(bp, 1) == (void *)(block + 18), "cpp Extract_Shape 1");
    CHECK(Extract_Shape(bp, 2) == (void *)(block + 34), "cpp Extract_Shape 2");
    CHECK(cnc_getshape_w32_td_extract_shape(bp, 0) == (void *)(block + 2), "rs Extract_Shape 0");
    CHECK(cnc_getshape_w32_td_extract_shape(bp, 1) == (void *)(block + 18), "rs Extract_Shape 1");
    CHECK(cnc_getshape_w32_td_extract_shape(bp, 2) == (void *)(block + 34), "rs Extract_Shape 2");
    CHECK(Extract_Shape(bp, 3) == nullptr && Extract_Shape(bp, -1) == nullptr && Extract_Shape(nullptr, 0) == nullptr, "cpp bounds null");
    CHECK(cnc_getshape_w32_td_extract_shape(bp, 3) == nullptr && cnc_getshape_w32_td_extract_shape(bp, -1) == nullptr && cnc_getshape_w32_td_extract_shape(nullptr, 0) == nullptr, "rs bounds null");
    std::printf("getshape_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
