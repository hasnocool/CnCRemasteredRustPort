// Differential test: MonoClass from TIBERIANDAWN/MONOC.CPP vs the
// cpp2rust translation.
//
// The C++ side is the extraction (`cpp/extracted/monoc_td`), the
// same body cpp2rust consumed, over the stub RAM backing store
// (`monocstub.cpp`, routed from `MonoSegment`). The Rust side
// drives the same table through the `cnc_monoc_td_stub_*` ABI, in
// lockstep.
//
// Swept: constructor defaults and the disabled gates; the TD
// `Set_Cursor` no-op (`x=y; y=x;`, the real body is
// `#ifdef FIX_ME_LATER`); Print (plain, tab stored verbatim, CR,
// LF, wrap+scroll at the bottom edge, Scroll's `Y--`); Printf;
// Text_Print (including its broken cursor restore); Draw_Box in
// SINGLE and DOUBLE styles; Clear (whole page, cursor not homed);
// View's page-0 swap and operator= (whose memcpy arguments are
// swapped in the shipped TD source, so the copy runs this -> src);
// and the C wrappers last (they leak their MonoClass by design),
// including the shipped Mono_Y-returns-Get_X bug. After every
// step the cursor getters, the enabled/current state and all
// sixteen RAM pages are compared byte for byte. `Scroll` is
// private in the TD header, so it is exercised only through
// Print's CR/LF/wrap paths.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/monoc_td -isystem cpp/win32shim \
//     cpp/harness/monoc_td_diff.cpp cpp/extracted/monoc_td/monoc.cpp \
//     cpp/extracted/monoc_td/monocstub.cpp \
//     rust/target/release/libcnc_monoc_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_monoc_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "monoc.h"

// Defined in MONOC.CPP:767-777 but never declared in MONOC.H.
void Mono_Put_Char(char, int);
void Mono_Scroll(int);
void Mono_View_Page(int);

extern "C" {
void cnc_monoc_td_stub_reset_pages(void);
void cnc_monoc_td_stub_page_snapshot(int page, unsigned char *out);
void cnc_monoc_td_enable(void);
void cnc_monoc_td_disable(void);
int cnc_monoc_td_is_enabled(void);
void *cnc_monoc_td_new(void);
void cnc_monoc_td_destroy(void *m);
void cnc_monoc_td_assign(void *dst, void *src);
void cnc_monoc_td_draw_box(void *m, int x, int y, int w, int h, int attrib, int thick);
void cnc_monoc_td_set_default_attribute(void *m, int attrib);
void cnc_monoc_td_clear(void *m);
void cnc_monoc_td_set_cursor(void *m, int x, int y);
void cnc_monoc_td_print(void *m, char const *text);
void cnc_monoc_td_printf(void *m, char const *fmt, int const *kinds,
                         int64_t const *ints, char const *const *strs, int n);
void cnc_monoc_td_text_print(void *m, char const *text, int x, int y, int attrib);
void cnc_monoc_td_view(void *m);
void cnc_monoc_td_scroll(void *m, int lines);
int cnc_monoc_td_get_x(void *m);
int cnc_monoc_td_get_y(void *m);
int cnc_monoc_td_current_page(void);
int cnc_monoc_td_current_is(void *m);
void cnc_monoc_td_mono_set_cursor(int x, int y);
int cnc_monoc_td_mono_printf(char const *fmt, int const *kinds,
                             int64_t const *ints, char const *const *strs, int n);
void cnc_monoc_td_mono_clear_screen(void);
void cnc_monoc_td_mono_text_print(void const *text, int x, int y, int attrib);
void cnc_monoc_td_mono_draw_rect(int x, int y, int w, int h, int attrib, int thick);
void cnc_monoc_td_mono_print(void const *text);
int cnc_monoc_td_mono_x(void);
int cnc_monoc_td_mono_y(void);
void cnc_monoc_td_mono_put_char(char c, int attrib);
void cnc_monoc_td_mono_scroll(int lines);
void cnc_monoc_td_mono_view_page(int page);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long got, long want, char const *what, int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %ld want %ld (case %d)\n", what, got,
                    want, index);
    }
}

void reset_pages_both(void) {
    MonoStub_Reset_Pages();
    cnc_monoc_td_stub_reset_pages();
}

void compare_pages(char const *what, int index) {
    unsigned char rbuf[4000];
    for (int page = 0; page < 16; page++) {
        cnc_monoc_td_stub_page_snapshot(page, rbuf);
        unsigned char const *cbuf = MonoStub_Page_Data(page);
        checks++;
        if (std::memcmp(cbuf, rbuf, 4000) != 0) {
            failures++;
            int first = -1;
            for (int i = 0; i < 4000; i++) {
                if (cbuf[i] != rbuf[i]) { first = i; break; }
            }
            std::printf("FAILURES: %s: page %d differs at byte %d "
                        "(cpp %u rust %u) (case %d)\n",
                        what, page, first,
                        first >= 0 ? cbuf[first] : 0,
                        first >= 0 ? rbuf[first] : 0, index);
        }
    }
}

struct Pair {
    MonoClass c;
    void *r;
    Pair() : r(cnc_monoc_td_new()) {}
    ~Pair() { cnc_monoc_td_destroy(r); }
    Pair(Pair const &) = delete;
    Pair &operator=(Pair const &) = delete;
};

void check_state(Pair &p, char const *what, int index) {
    check_eq(cnc_monoc_td_get_x(p.r), p.c.Get_X(), what, index);
    check_eq(cnc_monoc_td_get_y(p.r), p.c.Get_Y(), what, index);
    check_eq(cnc_monoc_td_is_enabled(), MonoClass::Is_Enabled(), what, index);
    check_eq(cnc_monoc_td_current_is(p.r),
             MonoClass::Get_Current() == &p.c ? 1 : 0, what, index);
    check_eq(cnc_monoc_td_current_page() >= 0,
             MonoClass::Get_Current() != NULL ? 1 : 0, what, index);
    compare_pages(what, index);
}

unsigned char cpp_cell(int page, int row, int col) {
    return MonoStub_Page_Data(page)[(row * 80 + col) * 2];
}

void case_ctor_disabled(int index) {
    Pair p;
    check_eq(p.c.Get_X(), 0, "ctor x", index);
    check_eq(p.c.Get_Y(), 0, "ctor y", index);
    check_eq(MonoClass::Is_Enabled(), 0, "starts disabled", index);
    // The constructor claims slot 0, so Get_Current() is this
    // object even before any View() (MONOC.CPP:106-112).
    check_eq(MonoClass::Get_Current() == &p.c ? 1 : 0, 1, "ctor current", index);
    p.c.Print("Hi");
    cnc_monoc_td_print(p.r, "Hi");
    p.c.Clear();
    cnc_monoc_td_clear(p.r);
    p.c.Draw_Box(0, 0, 5, 3, (char)2, MonoClass::SINGLE);
    cnc_monoc_td_draw_box(p.r, 0, 0, 5, 3, 2, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 0, 0), 0, "disabled print no-op", index);
    // TD Set_Cursor's live body is `x=y; y=x;` (MONOC.CPP:270-271):
    // a no-op, unlike the RA build.
    p.c.Set_Cursor(3, 4);
    cnc_monoc_td_set_cursor(p.r, 3, 4);
    check_eq(p.c.Get_X(), 0, "TD Set_Cursor no-op x", index);
    check_eq(p.c.Get_Y(), 0, "TD Set_Cursor no-op y", index);
    check_state(p, "ctor/disabled", index);
    MonoClass::Enable();
    cnc_monoc_td_enable();
}

void case_print(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_td_enable();
    p.c.Print("Hi");
    cnc_monoc_td_print(p.r, "Hi");
    check_eq(cpp_cell(0, 0, 0), 'H', "print H", index);
    check_eq(cpp_cell(0, 0, 1), 'i', "print i", index);
    check_state(p, "print basic", index);

    reset_pages_both();
    p.c.Text_Print("", 0, 0, (char)2);
    cnc_monoc_td_text_print(p.r, "", 0, 0, 2);
    // TD Print has no '\t' case: the tab is stored verbatim.
    p.c.Print("A\tB\rC");
    cnc_monoc_td_print(p.r, "A\tB\rC");
    check_eq(cpp_cell(0, 0, 1), '\t', "tab stored verbatim", index);
    check_eq(cpp_cell(0, 1, 0), 'C', "CR returns to startcol next line", index);
    check_state(p, "print tab/cr", index);

    reset_pages_both();
    p.c.Text_Print("", 0, 0, (char)2);
    cnc_monoc_td_text_print(p.r, "", 0, 0, 2);
    p.c.Print("A\nB");
    cnc_monoc_td_print(p.r, "A\nB");
    check_eq(cpp_cell(0, 1, 0), 'B', "LF next line col 0", index);
    check_state(p, "print lf", index);

    // LF off the bottom edge: Y++ to 25, Scroll(1) memmoves up and
    // decrements Y back to 24 (MONOC.CPP:460,341).
    reset_pages_both();
    p.c.Text_Print("", 0, 24, (char)2);
    cnc_monoc_td_text_print(p.r, "", 0, 24, 2);
    p.c.Print("AB\nC");
    cnc_monoc_td_print(p.r, "AB\nC");
    check_eq(cpp_cell(0, 23, 0), 'A', "scroll up AB row", index);
    check_eq(cpp_cell(0, 24, 0), 'C', "scroll then C on last row", index);
    check_eq(p.c.Get_Y(), 24, "scroll Y-- quirk", index);
    check_state(p, "print scroll", index);

    // Wrap past the right edge on the last row also scrolls.
    reset_pages_both();
    p.c.Text_Print("", 78, 24, (char)2);
    cnc_monoc_td_text_print(p.r, "", 78, 24, 2);
    p.c.Print("XYZ");
    cnc_monoc_td_print(p.r, "XYZ");
    check_eq(cpp_cell(0, 23, 78), 'X', "wrap scroll X", index);
    check_eq(cpp_cell(0, 24, 0), 'Z', "wrap scroll Z", index);
    check_state(p, "print wrap scroll", index);
}

void case_printf_text(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_td_enable();
    // Position the cursor with Text_Print("",...): Set_Cursor is a
    // no-op in TD, so the X/Y it sets directly survive.
    p.c.Text_Print("", 0, 10, (char)2);
    cnc_monoc_td_text_print(p.r, "", 0, 10, 2);
    p.c.Printf("%d-%s-%x", 42, "hi", 255u);
    int kinds[] = {0, 2, 1};
    int64_t ints[] = {42, 0, 255};
    char const *strs[] = {NULL, "hi", NULL};
    cnc_monoc_td_printf(p.r, "%d-%s-%x", kinds, ints, strs, 3);
    check_eq(cpp_cell(0, 10, 0), '4', "printf digit", index);
    check_eq(cpp_cell(0, 10, 7), 'f', "printf hex", index);
    check_state(p, "printf str", index);

    p.c.Text_Print("XY", 5, 5, (char)0x70);
    cnc_monoc_td_text_print(p.r, "XY", 5, 5, 0x70);
    check_eq(cpp_cell(0, 5, 5), 'X', "text_print X", index);
    // TD quirk: Text_Print's cursor restore is a Set_Cursor call,
    // which is a no-op, so the cursor stays at the print end.
    check_eq(p.c.Get_X(), 7, "text_print cursor not restored x", index);
    check_eq(p.c.Get_Y(), 5, "text_print cursor not restored y", index);
    check_state(p, "text_print str", index);
}

void case_box_clear(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_td_enable();
    p.c.Print("ABC");
    cnc_monoc_td_print(p.r, "ABC");
    reset_pages_both();
    p.c.Draw_Box(2, 2, 5, 3, (char)2, MonoClass::SINGLE);
    cnc_monoc_td_draw_box(p.r, 2, 2, 5, 3, 2, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 2, 2), 0xDA, "box SINGLE UL", index);
    check_eq(cpp_cell(0, 4, 6), 0xD9, "box SINGLE BR", index);
    p.c.Draw_Box(10, 2, 5, 3, (char)2, MonoClass::DOUBLE);
    cnc_monoc_td_draw_box(p.r, 10, 2, 5, 3, 2, MonoClass::DOUBLE);
    check_eq(cpp_cell(0, 2, 10), 0xC9, "box DOUBLE UL", index);
    check_state(p, "draw_box", index);

    // TD Clear fills the whole page (no sub-window) and its
    // Set_Cursor(0,0) call is a no-op, so the cursor stays put.
    reset_pages_both();
    p.c.Set_Default_Attribute((char)0x70);
    cnc_monoc_td_set_default_attribute(p.r, 0x70);
    p.c.Clear();
    cnc_monoc_td_clear(p.r);
    check_eq(cpp_cell(0, 0, 0), ' ', "clear origin", index);
    check_eq(cpp_cell(0, 24, 79), ' ', "clear far corner", index);
    check_eq(MonoStub_Page_Data(0)[1], 0x70, "clear attrib", index);
    check_state(p, "clear whole page", index);
}

void case_view_assign(int index) {
    Pair x;
    Pair y;
    MonoClass::Enable();
    cnc_monoc_td_enable();
    x.c.Print("AAA");
    cnc_monoc_td_print(x.r, "AAA");
    y.c.Print("BBB");
    cnc_monoc_td_print(y.r, "BBB");
    x.c.View();
    cnc_monoc_td_view(x.r);
    check_state(x, "view x", index);
    y.c.View();
    cnc_monoc_td_view(y.r);
    check_eq(cpp_cell(0, 0, 0), 'B', "view brings BBB to page 0", index);
    check_eq(cpp_cell(1, 0, 0), 'A', "view displaces AAA to page 1", index);
    check_state(y, "view y", index);
    check_state(x, "view displaced x", index);
    // TD operator= quirk (MONOC.CPP:583): memcpy's destination is
    // src's page, so x.c = y.c copies x's imagery (page 1, AAA)
    // over y's page 0 -- the visible page now shows AAA. The
    // trailing Set_Cursor(src.X, src.Y) is a no-op in TD.
    y.c.Print("Z");
    cnc_monoc_td_print(y.r, "Z");
    x.c = y.c;
    cnc_monoc_td_assign(x.r, y.r);
    check_eq(cpp_cell(0, 0, 0), 'A', "assign swapped: page0 gets AAA", index);
    check_eq(cpp_cell(1, 0, 0), 'A', "assign swapped: page1 still AAA", index);
    check_eq(x.c.Get_X(), 3, "assign cursor not copied (Set_Cursor no-op)", index);
    check_state(x, "assign swapped", index);
    check_state(y, "assign swapped src", index);
}

void case_c_wrappers(int index) {
    // Runs last: the wrappers leak their MonoClass by design.
    MonoClass::Enable();
    cnc_monoc_td_enable();
    reset_pages_both();
    check_eq(MonoClass::Get_Current() == NULL, 1, "no current before wrappers", index);
    Mono_Print("WRAP");
    cnc_monoc_td_mono_print("WRAP");
    check_eq(cpp_cell(0, 0, 0), 'W', "wrapper print", index);
    check_eq(Mono_X(), 4, "wrapper x", index);
    check_eq(cnc_monoc_td_mono_x(), Mono_X(), "wrapper x parity", index);
    Mono_Set_Cursor(3, 7);
    cnc_monoc_td_mono_set_cursor(3, 7);
    // TD Set_Cursor is a no-op and Mono_Y returns Get_X
    // (MONOC.CPP:761), so both still report the print-end X.
    check_eq(Mono_X(), 4, "wrapper set_cursor no-op x", index);
    check_eq(Mono_Y(), 4, "Mono_Y bug returns X", index);
    check_eq(cnc_monoc_td_mono_y(), Mono_Y(), "Mono_Y parity", index);

    int kinds[] = {0};
    int64_t ints[] = {21};
    char const *strs[] = {NULL};
    check_eq(Mono_Printf("%d", 21), 2, "wrapper printf len", index);
    check_eq(cnc_monoc_td_mono_printf("%d", kinds, ints, strs, 1), 2,
             "wrapper printf len parity", index);
    check_eq(cpp_cell(0, 0, 4), '2', "wrapper printf digit", index);

    Mono_Text_Print("TP", 0, 20, 2);
    cnc_monoc_td_mono_text_print("TP", 0, 20, 2);
    check_eq(Mono_X(), 2, "wrapper text_print cursor end x", index);
    check_eq(Mono_Y(), 2, "wrapper text_print Mono_Y is X", index);
    Mono_Draw_Rect(0, 21, 4, 3, 2, MonoClass::SINGLE);
    cnc_monoc_td_mono_draw_rect(0, 21, 4, 3, 2, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 21, 0), 0xDA, "wrapper draw rect corner", index);
    compare_pages("wrappers", index);

    // The three empty wrappers change nothing.
    Mono_Put_Char('Z', 2);
    cnc_monoc_td_mono_put_char('Z', 2);
    Mono_Scroll(1);
    cnc_monoc_td_mono_scroll(1);
    Mono_View_Page(0);
    cnc_monoc_td_mono_view_page(0);
    compare_pages("empty wrappers", index);

    Mono_Clear_Screen();
    cnc_monoc_td_mono_clear_screen();
    compare_pages("wrapper clear", index);

    MonoClass::Disable();
    cnc_monoc_td_disable();
    check_eq(Mono_Printf("%d", 21), 0, "disabled wrapper printf len", index);
    check_eq(cnc_monoc_td_mono_printf("%d", kinds, ints, strs, 1), 0,
             "disabled wrapper printf parity", index);
    Mono_Print("NOPE");
    cnc_monoc_td_mono_print("NOPE");
    compare_pages("disabled wrappers", index);
    MonoClass::Enable();
    cnc_monoc_td_enable();
}

} // namespace

int main() {
    MonoClass::Disable();
    cnc_monoc_td_disable();
    reset_pages_both();

    std::printf("MonoClass (Tiberian Dawn) differential test (original C++ "
                "semantics vs translated Rust)\n");
    int index = 0;
    case_ctor_disabled(index++);
    case_print(index++);
    case_printf_text(index++);
    case_box_clear(index++);
    case_view_assign(index++);
    case_c_wrappers(index++);
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
