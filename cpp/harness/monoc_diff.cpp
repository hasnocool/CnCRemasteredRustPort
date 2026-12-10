// Differential test: MonoClass from REDALERT/MONOC.CPP vs the
// cpp2rust translation.
//
// The C++ side is the extraction (`cpp/extracted/monoc`), the same
// body cpp2rust consumed, over the stub RAM backing store and
// `Text_String` table (`monocstub.cpp`). The Rust side drives the
// same tables through the `cnc_monoc_stub_*` ABI, in lockstep.
//
// Swept: constructor defaults and the disabled gates; Print
// (plain, tab, CR, LF, wrap+scroll at a sub-window edge); both
// Printf overloads; both Text_Print overloads (including the
// text==0 no-op); Fill_Attrib's `h >= SubH` guard quirk; Draw_Box
// in SINGLE and DOUBLE styles; Clear's transposed sub-window
// offsets; Sub_Window/Set_Cursor clamps; Scroll and Pan (both
// directions); View's page-0 swap and operator=; and the C
// wrappers last (they leak their MonoClass by design), including
// the shipped Mono_Y-returns-Get_X bug. After every step the
// cursor/size getters, the enabled/current state and all sixteen
// RAM pages are compared byte for byte.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/monoc -isystem cpp/win32shim \
//     cpp/harness/monoc_diff.cpp cpp/extracted/monoc/monoc.cpp \
//     cpp/extracted/monoc/monocstub.cpp \
//     rust/target/release/libcnc_monoc.a -lpthread -ldl -lm \
//     -o /tmp/cnc_monoc_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "monoc.h"

// Defined in MONOC.CPP:1097-1107 but never declared in MONOC.H.
void Mono_Put_Char(char, int);
void Mono_Scroll(int);
void Mono_View_Page(int);

extern "C" {
void cnc_monoc_stub_reset_pages(void);
void cnc_monoc_stub_clear_text_strings(void);
void cnc_monoc_stub_set_text_string(int id, char const *text);
void cnc_monoc_stub_page_snapshot(int page, unsigned char *out);
void cnc_monoc_enable(void);
void cnc_monoc_disable(void);
int cnc_monoc_is_enabled(void);
void *cnc_monoc_new(void);
void cnc_monoc_destroy(void *m);
void cnc_monoc_assign(void *dst, void *src);
void cnc_monoc_sub_window(void *m, int x, int y, int w, int h);
void cnc_monoc_fill_attrib(void *m, int x, int y, int w, int h, unsigned attrib);
void cnc_monoc_draw_box(void *m, int x, int y, int w, int h, unsigned attrib, unsigned thick);
void cnc_monoc_set_default_attribute(void *m, unsigned attrib);
void cnc_monoc_clear(void *m);
void cnc_monoc_set_cursor(void *m, int x, int y);
void cnc_monoc_print(void *m, char const *text);
void cnc_monoc_print_id(void *m, int id);
void cnc_monoc_printf(void *m, char const *fmt, int const *kinds,
                      int64_t const *ints, char const *const *strs, int n);
void cnc_monoc_printf_id(void *m, int id, int const *kinds,
                         int64_t const *ints, char const *const *strs, int n);
void cnc_monoc_text_print(void *m, char const *text, int x, int y, unsigned attrib);
void cnc_monoc_text_print_id(void *m, int id, int x, int y, unsigned attrib);
void cnc_monoc_view(void *m);
void cnc_monoc_scroll(void *m, int lines);
void cnc_monoc_pan(void *m, int cols);
int cnc_monoc_get_x(void *m);
int cnc_monoc_get_y(void *m);
int cnc_monoc_get_width(void *m);
int cnc_monoc_get_height(void *m);
int cnc_monoc_current_page(void);
int cnc_monoc_current_is(void *m);
void cnc_monoc_mono_set_cursor(int x, int y);
int cnc_monoc_mono_printf(char const *fmt, int const *kinds,
                          int64_t const *ints, char const *const *strs, int n);
int cnc_monoc_mono_printf_id(int id, int const *kinds,
                             int64_t const *ints, char const *const *strs, int n);
void cnc_monoc_mono_clear_screen(void);
void cnc_monoc_mono_text_print(void const *text, int x, int y, int attrib);
void cnc_monoc_mono_draw_rect(int x, int y, int w, int h, int attrib, int thick);
void cnc_monoc_mono_print(void const *text);
int cnc_monoc_mono_x(void);
int cnc_monoc_mono_y(void);
void cnc_monoc_mono_put_char(char c, int attrib);
void cnc_monoc_mono_scroll(int lines);
void cnc_monoc_mono_view_page(int page);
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
    cnc_monoc_stub_reset_pages();
}

void compare_pages(char const *what, int index) {
    unsigned char rbuf[4000];
    for (int page = 0; page < 16; page++) {
        cnc_monoc_stub_page_snapshot(page, rbuf);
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
    Pair() : r(cnc_monoc_new()) {}
    ~Pair() { cnc_monoc_destroy(r); }
    Pair(Pair const &) = delete;
    Pair &operator=(Pair const &) = delete;
};

void check_state(Pair &p, char const *what, int index) {
    check_eq(cnc_monoc_get_x(p.r), p.c.Get_X(), what, index);
    check_eq(cnc_monoc_get_y(p.r), p.c.Get_Y(), what, index);
    check_eq(cnc_monoc_get_width(p.r), p.c.Get_Width(), what, index);
    check_eq(cnc_monoc_get_height(p.r), p.c.Get_Height(), what, index);
    check_eq(cnc_monoc_is_enabled(), MonoClass::Is_Enabled() ? 1 : 0, what, index);
    check_eq(cnc_monoc_current_is(p.r),
             MonoClass::Get_Current() == &p.c ? 1 : 0, what, index);
    check_eq(cnc_monoc_current_page() >= 0,
             MonoClass::Get_Current() != NULL ? 1 : 0, what, index);
    compare_pages(what, index);
}

unsigned char cpp_cell(int page, int row, int col) {
    return MonoStub_Page_Data(page)[(row * 80 + col) * 2];
}

void case_ctor_disabled(int index) {
    Pair p;
    check_eq(p.c.Get_X(), 0, "ctor x", index);
    check_eq(p.c.Get_Width(), 80, "ctor w", index);
    check_eq(p.c.Get_Height(), 25, "ctor h", index);
    check_eq(MonoClass::Is_Enabled(), 0, "starts disabled", index);
    p.c.Print("Hi");
    cnc_monoc_print(p.r, "Hi");
    p.c.Clear();
    cnc_monoc_clear(p.r);
    p.c.Draw_Box(0, 0, 5, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    cnc_monoc_draw_box(p.r, 0, 0, 5, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 0, 0), 0, "disabled print no-op", index);
    // Set_Cursor is not Enabled-gated (the gate is #if (0)).
    p.c.Set_Cursor(3, 4);
    cnc_monoc_set_cursor(p.r, 3, 4);
    check_state(p, "ctor/disabled", index);
    MonoClass::Enable();
    cnc_monoc_enable();
}

void case_print(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_enable();
    p.c.Print("Hi");
    cnc_monoc_print(p.r, "Hi");
    check_eq(cpp_cell(0, 0, 0), 'H', "print H", index);
    check_eq(cpp_cell(0, 0, 1), 'i', "print i", index);
    check_state(p, "print basic", index);

    reset_pages_both();
    p.c.Set_Cursor(0, 0);
    cnc_monoc_set_cursor(p.r, 0, 0);
    p.c.Print("A\tB\rC");
    cnc_monoc_print(p.r, "A\tB\rC");
    check_eq(cpp_cell(0, 0, 1), ' ', "tab becomes space", index);
    check_eq(cpp_cell(0, 1, 0), 'C', "CR returns to startcol next line", index);
    check_state(p, "print tab/cr", index);

    reset_pages_both();
    p.c.Set_Cursor(0, 0);
    cnc_monoc_set_cursor(p.r, 0, 0);
    p.c.Print("A\nB");
    cnc_monoc_print(p.r, "A\nB");
    check_eq(cpp_cell(0, 1, 0), 'B', "LF next line col 0", index);
    check_state(p, "print lf", index);

    // Wrap + scroll inside a 5x2 sub-window.
    reset_pages_both();
    p.c.Sub_Window(0, 0, 5, 2);
    cnc_monoc_sub_window(p.r, 0, 0, 5, 2);
    p.c.Set_Cursor(0, 0);
    cnc_monoc_set_cursor(p.r, 0, 0);
    p.c.Print("1234567890ABC");
    cnc_monoc_print(p.r, "1234567890ABC");
    check_state(p, "print wrap/scroll", index);
}

void case_printf_text(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_enable();
    p.c.Set_Cursor(0, 10);
    cnc_monoc_set_cursor(p.r, 0, 10);
    p.c.Printf("%d-%s-%x", 42, "hi", 255u);
    int kinds[] = {0, 2, 1};
    int64_t ints[] = {42, 0, 255};
    char const *strs[] = {NULL, "hi", NULL};
    cnc_monoc_printf(p.r, "%d-%s-%x", kinds, ints, strs, 3);
    check_eq(cpp_cell(0, 10, 0), '4', "printf digit", index);
    check_eq(cpp_cell(0, 10, 7), 'f', "printf hex", index);
    check_state(p, "printf str", index);

    reset_pages_both();
    p.c.Sub_Window(0, 0, -1, -1);
    cnc_monoc_sub_window(p.r, 0, 0, -1, -1);
    p.c.Set_Cursor(0, 11);
    cnc_monoc_set_cursor(p.r, 0, 11);
    p.c.Printf(9, 3, 4);
    int kinds2[] = {0, 0};
    int64_t ints2[] = {3, 4};
    cnc_monoc_printf_id(p.r, 9, kinds2, ints2, strs, 2);
    check_eq(cpp_cell(0, 11, 1), '+', "printf id plus", index);
    check_state(p, "printf id", index);

    p.c.Set_Cursor(1, 1);
    cnc_monoc_set_cursor(p.r, 1, 1);
    p.c.Text_Print("XY", 5, 5, MonoClass::INVERSE);
    cnc_monoc_text_print(p.r, "XY", 5, 5, MonoClass::INVERSE);
    check_eq(cpp_cell(0, 5, 5), 'X', "text_print X", index);
    check_state(p, "text_print str", index);

    p.c.Text_Print(0, 9, 9, MonoClass::INVERSE);
    cnc_monoc_text_print_id(p.r, 0, 9, 9, MonoClass::INVERSE);
    check_eq(cpp_cell(0, 9, 9), 0, "text_print id 0 no-op", index);
    p.c.Text_Print(7, 3, 3, MonoClass::NORMAL);
    cnc_monoc_text_print_id(p.r, 7, 3, 3, MonoClass::NORMAL);
    check_eq(cpp_cell(0, 3, 3), 'S', "text_print id S", index);
    check_state(p, "text_print id", index);

    p.c.Print(7);
    cnc_monoc_print_id(p.r, 7);
    check_state(p, "print id", index);
}

void case_fill_box_clear(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_enable();
    p.c.Print("ABC");
    cnc_monoc_print(p.r, "ABC");
    // h >= SubH guard quirk: 25-row fill is rejected outright.
    p.c.Fill_Attrib(0, 0, 3, 25, MonoClass::INVERSE);
    cnc_monoc_fill_attrib(p.r, 0, 0, 3, 25, MonoClass::INVERSE);
    check_eq(MonoStub_Page_Data(0)[1], MonoClass::NORMAL, "fill guard h>=SubH", index);
    p.c.Fill_Attrib(0, 0, 3, 24, MonoClass::INVERSE);
    cnc_monoc_fill_attrib(p.r, 0, 0, 3, 24, MonoClass::INVERSE);
    check_eq(MonoStub_Page_Data(0)[1], MonoClass::INVERSE, "fill attrib applied", index);
    check_state(p, "fill_attrib", index);

    reset_pages_both();
    p.c.Draw_Box(2, 2, 5, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    cnc_monoc_draw_box(p.r, 2, 2, 5, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 2, 2), 0xDA, "box SINGLE UL", index);
    check_eq(cpp_cell(0, 4, 6), 0xD9, "box SINGLE BR", index);
    p.c.Draw_Box(10, 2, 5, 3, MonoClass::NORMAL, MonoClass::DOUBLE);
    cnc_monoc_draw_box(p.r, 10, 2, 5, 3, MonoClass::NORMAL, MonoClass::DOUBLE);
    check_eq(cpp_cell(0, 2, 10), 0xC9, "box DOUBLE UL", index);
    check_state(p, "draw_box", index);

    // Clear writes Data[rows+SubX][cols+SubY] (transposed offsets).
    reset_pages_both();
    p.c.Sub_Window(2, 3, 10, 5);
    cnc_monoc_sub_window(p.r, 2, 3, 10, 5);
    p.c.Set_Default_Attribute(MonoClass::INVERSE);
    cnc_monoc_set_default_attribute(p.r, MonoClass::INVERSE);
    p.c.Clear();
    cnc_monoc_clear(p.r);
    check_eq(cpp_cell(0, 2, 3), ' ', "clear transposed origin", index);
    check_eq(cpp_cell(0, 3, 2), 0, "clear transposed untouched", index);
    check_state(p, "clear transposed", index);
}

void case_clamps(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_enable();
    p.c.Sub_Window(100, 100, -1, -1);
    cnc_monoc_sub_window(p.r, 100, 100, -1, -1);
    check_eq(p.c.Get_Width(), 1, "subwindow clamp w", index);
    check_eq(p.c.Get_Height(), 1, "subwindow clamp h", index);
    check_state(p, "subwindow clamp hi", index);
    p.c.Sub_Window(-5, -5, 10, 10);
    cnc_monoc_sub_window(p.r, -5, -5, 10, 10);
    check_state(p, "subwindow clamp lo", index);
    p.c.Sub_Window(0, 0, -1, -1);
    cnc_monoc_sub_window(p.r, 0, 0, -1, -1);
    p.c.Set_Cursor(1000, -3);
    cnc_monoc_set_cursor(p.r, 1000, -3);
    check_eq(p.c.Get_X(), 80, "cursor clamp x to SubW", index);
    check_eq(p.c.Get_Y(), 0, "cursor clamp y lo", index);
    p.c.Set_Cursor(5, 100);
    cnc_monoc_set_cursor(p.r, 5, 100);
    check_eq(p.c.Get_Y(), 25, "cursor clamp y to SubH", index);
    check_state(p, "clamps", index);
}

void case_scroll_pan(int index) {
    Pair p;
    MonoClass::Enable();
    cnc_monoc_enable();
    p.c.Print("L1\nL2\nL3");
    cnc_monoc_print(p.r, "L1\nL2\nL3");
    p.c.Scroll(1);
    cnc_monoc_scroll(p.r, 1);
    check_eq(cpp_cell(0, 0, 1), '2', "scroll up", index);
    check_eq(cpp_cell(0, 24, 0), ' ', "scroll blanks bottom row", index);
    check_state(p, "scroll 1", index);
    p.c.Scroll(0);
    cnc_monoc_scroll(p.r, 0);
    p.c.Scroll(-3);
    cnc_monoc_scroll(p.r, -3);
    check_state(p, "scroll nonpositive no-op", index);

    reset_pages_both();
    p.c.Set_Cursor(0, 0);
    cnc_monoc_set_cursor(p.r, 0, 0);
    p.c.Print("ABCDE");
    cnc_monoc_print(p.r, "ABCDE");
    p.c.Pan(2);
    cnc_monoc_pan(p.r, 2);
    check_eq(cpp_cell(0, 0, 0), 'C', "pan right", index);
    check_eq(cpp_cell(0, 0, 78), ' ', "pan blanks right edge", index);
    check_state(p, "pan +2", index);
    p.c.Pan(-1);
    cnc_monoc_pan(p.r, -1);
    check_state(p, "pan -1", index);
    p.c.Pan(0);
    cnc_monoc_pan(p.r, 0);
    check_state(p, "pan 0", index);
}

void case_view_assign(int index) {
    Pair x;
    Pair y;
    MonoClass::Enable();
    cnc_monoc_enable();
    x.c.Print("AAA");
    cnc_monoc_print(x.r, "AAA");
    y.c.Print("BBB");
    cnc_monoc_print(y.r, "BBB");
    x.c.View();
    cnc_monoc_view(x.r);
    check_state(x, "view x", index);
    y.c.View();
    cnc_monoc_view(y.r);
    check_eq(cpp_cell(0, 0, 0), 'B', "view brings BBB to page 0", index);
    check_eq(cpp_cell(1, 0, 0), 'A', "view displaces AAA to page 1", index);
    check_state(y, "view y", index);
    check_state(x, "view displaced x", index);
    x.c = y.c;
    cnc_monoc_assign(x.r, y.r);
    check_eq(cpp_cell(1, 0, 0), 'B', "assign copies imagery", index);
    check_state(x, "assign", index);
}

void case_c_wrappers(int index) {
    // Runs last: the wrappers leak their MonoClass by design.
    MonoClass::Enable();
    cnc_monoc_enable();
    reset_pages_both();
    check_eq(MonoClass::Get_Current() == NULL, 1, "no current before wrappers", index);
    Mono_Print("WRAP");
    cnc_monoc_mono_print("WRAP");
    check_eq(cpp_cell(0, 0, 0), 'W', "wrapper print", index);
    check_eq(Mono_X(), 4, "wrapper x", index);
    check_eq(cnc_monoc_mono_x(), Mono_X(), "wrapper x parity", index);
    Mono_Set_Cursor(3, 7);
    cnc_monoc_mono_set_cursor(3, 7);
    // Shipped bug: Mono_Y returns Get_X (MONOC.CPP:1091).
    check_eq(Mono_Y(), 3, "Mono_Y bug returns X", index);
    check_eq(cnc_monoc_mono_y(), Mono_Y(), "Mono_Y parity", index);

    int kinds[] = {0};
    int64_t ints[] = {21};
    char const *strs[] = {NULL};
    check_eq(Mono_Printf("%d", 21), 2, "wrapper printf len", index);
    check_eq(cnc_monoc_mono_printf("%d", kinds, ints, strs, 1), 2,
             "wrapper printf len parity", index);
    check_eq(cpp_cell(0, 7, 3), '2', "wrapper printf digit", index);

    int kinds2[] = {0, 0};
    int64_t ints2[] = {5, 6};
    check_eq(Mono_Printf(9, 5, 6), 3, "wrapper printf id len", index);
    check_eq(cnc_monoc_mono_printf_id(9, kinds2, ints2, strs, 2), 3,
             "wrapper printf id len parity", index);

    Mono_Text_Print("TP", 0, 20, MonoClass::NORMAL);
    cnc_monoc_mono_text_print("TP", 0, 20, MonoClass::NORMAL);
    Mono_Draw_Rect(0, 21, 4, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    cnc_monoc_mono_draw_rect(0, 21, 4, 3, MonoClass::NORMAL, MonoClass::SINGLE);
    check_eq(cpp_cell(0, 21, 0), 0xDA, "wrapper draw rect corner", index);
    compare_pages("wrappers", index);

    // The three empty wrappers change nothing.
    Mono_Put_Char('Z', MonoClass::NORMAL);
    cnc_monoc_mono_put_char('Z', MonoClass::NORMAL);
    Mono_Scroll(1);
    cnc_monoc_mono_scroll(1);
    Mono_View_Page(0);
    cnc_monoc_mono_view_page(0);
    compare_pages("empty wrappers", index);

    Mono_Clear_Screen();
    cnc_monoc_mono_clear_screen();
    compare_pages("wrapper clear", index);

    MonoClass::Disable();
    cnc_monoc_disable();
    check_eq(Mono_Printf("%d", 21), 0, "disabled wrapper printf len", index);
    check_eq(cnc_monoc_mono_printf("%d", kinds, ints, strs, 1), 0,
             "disabled wrapper printf parity", index);
    Mono_Print("NOPE");
    cnc_monoc_mono_print("NOPE");
    compare_pages("disabled wrappers", index);
    MonoClass::Enable();
    cnc_monoc_enable();
}

} // namespace

int main() {
    MonoStub_Clear_Text_Strings();
    MonoStub_Set_Text_String(7, "SEVEN");
    MonoStub_Set_Text_String(9, "%d+%d");
    cnc_monoc_stub_clear_text_strings();
    cnc_monoc_stub_set_text_string(7, "SEVEN");
    cnc_monoc_stub_set_text_string(9, "%d+%d");
    MonoClass::Disable();
    cnc_monoc_disable();
    reset_pages_both();

    std::printf("MonoClass differential test (original C++ semantics vs "
                "translated Rust)\n");
    int index = 0;
    case_ctor_disabled(index++);
    case_print(index++);
    case_printf_text(index++);
    case_fill_box_clear(index++);
    case_clamps(index++);
    case_scroll_pan(index++);
    case_view_assign(index++);
    case_c_wrappers(index++);
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
