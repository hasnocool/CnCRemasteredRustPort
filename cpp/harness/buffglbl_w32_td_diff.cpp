// Differential test: TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/buffglbl_w32_td -isystem cpp/win32shim \
//   cpp/harness/buffglbl_w32_td_diff.cpp cpp/extracted/buffglbl_w32_td/buffglbl.cpp \
//   rust/target/release/libcnc_buffglbl_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_buffglbl_w32_td_diff
#include <cstdio>
#include <cstdint>
#include "buffglbl.h"
extern "C" {
void *cnc_buffglbl_w32_td_logic_page(void);
void cnc_buffglbl_w32_td_set_logic_page(void *);
int cnc_buffglbl_w32_td_icon_cache_allowed(void);
void cnc_buffglbl_w32_td_set_icon_cache_allowed(int);
void *cnc_buffglbl_w32_td_focus_loss_function(void);
void cnc_buffglbl_w32_td_set_focus_loss_function(void *);
void *cnc_buffglbl_w32_td_blit_to_vvpc(void);
void cnc_buffglbl_w32_td_set_blit_to_vvpc(void *);
void *cnc_buffglbl_w32_td_scale_to_vvpc(void);
void cnc_buffglbl_w32_td_set_scale_to_vvpc(void *);
void cnc_buffglbl_w32_td_reset_all(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static int focus_calls_cpp = 0;
static void count_focus_cpp(void) { focus_calls_cpp++; }
static BOOL blit_dummy(void *, void *, int, int, int, int, int, int, BOOL) { return TRUE; }
static BOOL scale_dummy(void *, void *, int, int, int, int, int, int, int, int, BOOL, char *) { return TRUE; }
int main() {
    // Shipped defaults on both sides.
    CHECK(IconCacheAllowed == TRUE, "cpp IconCacheAllowed==TRUE");
    CHECK(cnc_buffglbl_w32_td_icon_cache_allowed() == 1, "rs IconCacheAllowed==1");
    CHECK(LogicPage == nullptr, "cpp LogicPage null");
    CHECK(cnc_buffglbl_w32_td_logic_page() == nullptr, "rs LogicPage null");
    CHECK(Gbuffer_Focus_Loss_Function == nullptr, "cpp focus null");
    CHECK(cnc_buffglbl_w32_td_focus_loss_function() == nullptr, "rs focus null");
    CHECK(GVPC_Blit_to_VVPC_Func == nullptr, "cpp blit null");
    CHECK(cnc_buffglbl_w32_td_blit_to_vvpc() == nullptr, "rs blit null");
    CHECK(GVPC_Scale_To_VVPC == nullptr, "cpp scale null");
    CHECK(cnc_buffglbl_w32_td_scale_to_vvpc() == nullptr, "rs scale null");

    // Setters roundtrip.
    static char dummy_page[8];
    LogicPage = (GraphicViewPortClass *)dummy_page;
    cnc_buffglbl_w32_td_set_logic_page(dummy_page);
    CHECK(LogicPage == (GraphicViewPortClass *)dummy_page, "cpp LogicPage set");
    CHECK(cnc_buffglbl_w32_td_logic_page() == dummy_page, "rs LogicPage set");
    IconCacheAllowed = FALSE;
    cnc_buffglbl_w32_td_set_icon_cache_allowed(0);
    CHECK(IconCacheAllowed == FALSE && cnc_buffglbl_w32_td_icon_cache_allowed() == 0, "IconCacheAllowed 0 both");

    Gbuffer_Focus_Loss_Function = count_focus_cpp;
    cnc_buffglbl_w32_td_set_focus_loss_function((void *)(uintptr_t)&count_focus_cpp);
    Gbuffer_Focus_Loss_Function();
    typedef void (*FocusFn)(void);
    FocusFn rs_focus = (FocusFn)(uintptr_t)cnc_buffglbl_w32_td_focus_loss_function();
    CHECK(rs_focus != nullptr, "rs focus non-null");
    if (rs_focus) rs_focus();
    CHECK(focus_calls_cpp == 2, "focus called once per side");

    GVPC_Blit_to_VVPC_Func = blit_dummy;
    cnc_buffglbl_w32_td_set_blit_to_vvpc((void *)(uintptr_t)&blit_dummy);
    CHECK(cnc_buffglbl_w32_td_blit_to_vvpc() == (void *)(uintptr_t)&blit_dummy, "rs blit set");
    GVPC_Scale_To_VVPC = scale_dummy;
    cnc_buffglbl_w32_td_set_scale_to_vvpc((void *)(uintptr_t)&scale_dummy);
    CHECK(cnc_buffglbl_w32_td_scale_to_vvpc() == (void *)(uintptr_t)&scale_dummy, "rs scale set");

    // Reset Rust side restores shipped defaults.
    cnc_buffglbl_w32_td_reset_all();
    CHECK(cnc_buffglbl_w32_td_icon_cache_allowed() == 1, "rs reset icon");
    CHECK(cnc_buffglbl_w32_td_logic_page() == nullptr, "rs reset logic");
    CHECK(cnc_buffglbl_w32_td_focus_loss_function() == nullptr, "rs reset focus");
    std::printf("buffglbl_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
