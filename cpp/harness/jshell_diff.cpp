// Differential test: REDALERT/JSHELL.CPP vs the cpp2rust translation.
//
// The unit is the icon/window/table shell plus the file helpers. There is no
// game state to sweep, so the harness drives every shipped path with identical
// inputs on both sides:
//
//   * `Small_Icon` over a mounted set (the RA layout stores Icons/Map as
//     32-bit offsets);
//   * `Set_Window`, which Red Alert stores unchanged (no >>3);
//   * the two translucent-table builders and the two fading tables over the
//     same 256-entry palette;
//   * `Load_Uncompress` and `Load_Picture` over a NOCOMPRESS file;
//   * `Load_Alloc_Data`.
//
// The 32-bit layouts are compared too: a widened `long` still compiles and
// silently shifts the icon offsets.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>

#include "jshell.h"

// C ABI of the Rust translation.
extern "C" {
const unsigned char *cnc_jshell_small_icon(const void *set, int iconnum);
void cnc_jshell_set_window(int window, int x, int y, int w, int h);
int cnc_jshell_window_entry(int window, int index);
int cnc_jshell_translucent_table_size(int count);
void *cnc_jshell_build_translucent_table(const void *palette, const void *controls,
                                          int count, void *buffer);
void *cnc_jshell_conquer_build_translucent_table(const void *palette,
                                                  const void *controls, int count,
                                                  void *buffer);
void *cnc_jshell_make_fading_table(const void *palette, void *dest, int color,
                                   int frac);
void *cnc_jshell_conquer_build_fading_table(const void *palette, void *dest,
                                            int color, int frac);
int cnc_jshell_load_uncompress(void *file, void *scratch, void *dest,
                               void *reserved);
void *cnc_jshell_load_alloc_data(void *file);
int cnc_jshell_load_picture(const char *name, void *scratch, void *dest,
                            unsigned char *palette);
void cnc_jshell_set_test_file(const unsigned char *data, int size);
void cnc_jshell_palette_set(void *palette, unsigned index, unsigned char r,
                            unsigned char g, unsigned char b);
int cnc_jshell_running_as_dll(void);
void cnc_jshell_set_running_as_dll(int value);
size_t cnc_jshell_sizeof_icon_type(void);
size_t cnc_jshell_sizeof_file_class(void);
size_t cnc_jshell_sizeof_buffer_class(void);
size_t cnc_jshell_sizeof_palette_class(void);
size_t cnc_jshell_sizeof_rgb_class(void);
size_t cnc_jshell_sizeof_comp_header(void);
size_t cnc_jshell_sizeof_tlucent(void);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const std::string &what)
{
    ++checks;
    if (!ok) {
        ++failures;
        std::printf("FAIL: %s\n", what.c_str());
    }
}

void check_eq(const std::string &what, long long got, long long want)
{
    check(got == want, what + " (C++ " + std::to_string(want) + " vs Rust " +
                           std::to_string(got) + ")");
}

void compare_bytes(const std::string &what, const unsigned char *cpp,
                   const unsigned char *rust, size_t count)
{
    for (size_t i = 0; i < count; ++i) {
        if (cpp[i] != rust[i]) {
            check(false, what + "[" + std::to_string(i) + "] (C++ " +
                             std::to_string(cpp[i]) + " vs Rust " +
                             std::to_string(rust[i]) + ")");
            return;
        }
    }
    check(true, what);
}

unsigned char *build_set()
{
    unsigned char *set = new unsigned char[2048];
    for (int i = 0; i < 2048; ++i) set[i] = (unsigned char)(i * 7 + 1);
    IControl_Type * icon = (IControl_Type *)set;
    icon->Map = 256;
    icon->Icons = 512;
    set[256] = 0;
    for (int i = 0; i < 24 * 24; ++i) set[512 + i] = (unsigned char)(i * 7 + 1);
    return set;
}

} // namespace

int main()
{
    // Layouts: the shipped Win32 widths, pinned on both sides.
    check_eq("sizeof(IControl_Type)", (long long)cnc_jshell_sizeof_icon_type(),
             (long long)sizeof(IControl_Type));
    check_eq("sizeof(FileClass)", (long long)cnc_jshell_sizeof_file_class(),
             (long long)sizeof(FileClass));
    check_eq("sizeof(BufferClass)", (long long)cnc_jshell_sizeof_buffer_class(),
             (long long)sizeof(BufferClass));
    check_eq("sizeof(PaletteClass)", (long long)cnc_jshell_sizeof_palette_class(),
             (long long)sizeof(PaletteClass));
    check_eq("sizeof(RGBClass)", (long long)cnc_jshell_sizeof_rgb_class(),
             (long long)sizeof(RGBClass));
    check_eq("sizeof(CompHeaderType)", (long long)cnc_jshell_sizeof_comp_header(),
             (long long)sizeof(CompHeaderType));
    check_eq("sizeof(TLucentType)", (long long)cnc_jshell_sizeof_tlucent(),
             (long long)sizeof(TLucentType));

    // Small_Icon over the same mounted set.
    {
        unsigned char *set = build_set();
        const unsigned char *c = (const unsigned char *)Small_Icon(set, 0);
        const unsigned char *r = cnc_jshell_small_icon(set, 0);
        compare_bytes("Small_Icon", c, r, 9);
        delete[] set;
    }

    // Set_Window: Red Alert stores the four values unchanged.
    for (int i = 0; i < 16; ++i) for (int j = 0; j < 8; ++j) WindowList[i][j] = 0;
    Set_Window(2, 9, 4, 19, 7);
    cnc_jshell_set_window(2, 9, 4, 19, 7);
    check_eq("WindowList[2][WINDOWWIDTH]", (long long)cnc_jshell_window_entry(2, WINDOWWIDTH),
             (long long)WindowList[2][WINDOWWIDTH]);
    check_eq("WindowList[2][WINDOWHEIGHT]", (long long)cnc_jshell_window_entry(2, WINDOWHEIGHT),
             (long long)WindowList[2][WINDOWHEIGHT]);
    check_eq("WindowList[2][WINDOWX]", (long long)cnc_jshell_window_entry(2, WINDOWX),
             (long long)WindowList[2][WINDOWX]);
    check_eq("WindowList[2][WINDOWY]", (long long)cnc_jshell_window_entry(2, WINDOWY),
             (long long)WindowList[2][WINDOWY]);
    check_eq("WindowList[1][WINDOWX]", (long long)cnc_jshell_window_entry(1, WINDOWX),
             (long long)WindowList[1][WINDOWX]);

    check_eq("Translucent_Table_Size(0)", (long long)cnc_jshell_translucent_table_size(0),
             (long long)Translucent_Table_Size(0));
    check_eq("Translucent_Table_Size(3)", (long long)cnc_jshell_translucent_table_size(3),
             (long long)Translucent_Table_Size(3));
    check_eq("Translucent_Table_Size(7)", (long long)cnc_jshell_translucent_table_size(7),
             (long long)Translucent_Table_Size(7));

    // The same 256-entry palette on both sides.
    static PaletteClass cpal;
    unsigned char *rpal = new unsigned char[sizeof(PaletteClass)];
    std::memset(rpal, 0, sizeof(PaletteClass));
    for (int i = 0; i < 256; ++i) {
        cpal[i] = RGBClass((unsigned char)i, (unsigned char)(255 - i),
                           (unsigned char)(i * 3));
        cnc_jshell_palette_set(rpal, (unsigned)i, (unsigned char)i,
                               (unsigned char)(255 - i), (unsigned char)(i * 3));
    }
    compare_bytes("PaletteClass bytes", (const unsigned char *)&cpal, rpal,
                  sizeof(PaletteClass));

    TLucentType controls[2] = {{7, 200, 128, 0}, {9, 240, 64, 0}};

    // The two translucent-table builders.
    {
        unsigned char ctable[256 + 256 * 2];
        unsigned char rtable[256 + 256 * 2];
        std::memset(ctable, 0, sizeof(ctable));
        std::memset(rtable, 0, sizeof(rtable));
        void *c = Build_Translucent_Table(cpal, controls, 2, ctable);
        void *r = cnc_jshell_build_translucent_table(&cpal, controls, 2, rtable);
        check(c == (void *)ctable, "Build_Translucent_Table returns its buffer");
        check(r == (void *)rtable, "Build_Translucent_Table Rust returns its buffer");
        compare_bytes("Build_Translucent_Table", ctable, rtable, sizeof(ctable));

        std::memset(ctable, 0, sizeof(ctable));
        std::memset(rtable, 0, sizeof(rtable));
        c = Conquer_Build_Translucent_Table(cpal, controls, 2, ctable);
        r = cnc_jshell_conquer_build_translucent_table(&cpal, controls, 2, rtable);
        check(c == (void *)ctable,
              "Conquer_Build_Translucent_Table returns its buffer");
        check(r == (void *)rtable,
              "Conquer_Build_Translucent_Table Rust returns its buffer");
        compare_bytes("Conquer_Build_Translucent_Table", ctable, rtable,
                      sizeof(ctable));
    }

    // The two fading tables.
    {
        unsigned char cfade[256];
        unsigned char rfade[256];
        std::memset(cfade, 0, sizeof(cfade));
        std::memset(rfade, 0, sizeof(rfade));
        void *c = Make_Fading_Table(cpal, cfade, 200, 128);
        void *r = cnc_jshell_make_fading_table(&cpal, rfade, 200, 128);
        check(c == (void *)cfade, "Make_Fading_Table returns its buffer");
        check(r == (void *)rfade, "Make_Fading_Table Rust returns its buffer");
        compare_bytes("Make_Fading_Table", cfade, rfade, 256);

        std::memset(cfade, 0, sizeof(cfade));
        std::memset(rfade, 0, sizeof(rfade));
        c = Conquer_Build_Fading_Table(cpal, cfade, 240, 64);
        r = cnc_jshell_conquer_build_fading_table(&cpal, rfade, 240, 64);
        check(c == (void *)cfade, "Conquer_Build_Fading_Table returns its buffer");
        check(r == (void *)rfade, "Conquer_Build_Fading_Table Rust returns its buffer");
        compare_bytes("Conquer_Build_Fading_Table", cfade, rfade, 256);
    }

    // A NOCOMPRESS file: two declared-size bytes, the header, then the bytes.
    unsigned char file[2 + 32];
    std::memset(file, 0, sizeof(file));
    CompHeaderType * hdr = (CompHeaderType *)(file + 2);
    hdr->Method = NOCOMPRESS;
    hdr->pad = 0;
    hdr->Size = 5;
    hdr->Skip = 0;
    unsigned short declared = (unsigned short)(sizeof(CompHeaderType) + 5);
    file[0] = (unsigned char)(declared & 0xFF);
    file[1] = (unsigned char)(declared >> 8);
    for (int i = 0; i < 5; ++i) {
        file[2 + sizeof(CompHeaderType) + i] = (unsigned char)(0xA0 + i);
    }

    {
        FileClass cfile;
        cfile.Data = file;
        cfile.DataSize = sizeof(CompHeaderType) + 7;
        FileClass rfile;
        rfile.Data = file;
        rfile.DataSize = sizeof(CompHeaderType) + 7;

        unsigned char cscratch[32], rscratch[32];
        unsigned char cdest[32], rdest[32];
        std::memset(cscratch, 0, sizeof(cscratch));
        std::memset(rscratch, 0, sizeof(rscratch));
        std::memset(cdest, 0, sizeof(cdest));
        std::memset(rdest, 0, sizeof(rdest));
        BufferClass csb(cscratch, 32);
        BufferClass crb(rscratch, 32);
        BufferClass cdb(cdest, 32);
        BufferClass crd(rdest, 32);

        int c = (int)Load_Uncompress(cfile, csb, cdb, 0);
        int r = cnc_jshell_load_uncompress(&rfile, &crb, &crd, 0);
        check_eq("Load_Uncompress size", r, c);
        check_eq("Load_Uncompress file closed", rfile.OpenFlag, cfile.OpenFlag);
        compare_bytes("Load_Uncompress dest", cdest, rdest, 5);

        // Load_Picture over the mounted bytes.
        CCFile_Test_Data = file;
        CCFile_Test_Size = sizeof(CompHeaderType) + 7;
        cnc_jshell_set_test_file(file, sizeof(CompHeaderType) + 7);
        std::memset(cdest, 0, sizeof(cdest));
        std::memset(rdest, 0, sizeof(rdest));
        c = Load_Picture("anything", csb, cdb, 0, BM_MCGA);
        r = cnc_jshell_load_picture("anything", &crb, &crd, 0);
        check_eq("Load_Picture answer", r, c);
        compare_bytes("Load_Picture dest", cdest, rdest, 5);

        // Load_Alloc_Data: the whole file.
        FileClass cfile2;
        cfile2.Data = file + 2 + sizeof(CompHeaderType);
        cfile2.DataSize = 5;
        FileClass rfile2;
        rfile2.Data = file + 2 + sizeof(CompHeaderType);
        rfile2.DataSize = 5;
        unsigned char *cdata = (unsigned char *)Load_Alloc_Data(cfile2);
        unsigned char *rdata = (unsigned char *)cnc_jshell_load_alloc_data(&rfile2);
        check(cdata != 0 && rdata != 0, "Load_Alloc_Data is non-null");
        if (cdata && rdata) {
            compare_bytes("Load_Alloc_Data", cdata, rdata, 5);
        }
        delete[] cdata;
        // The Rust block is a leaked `Vec`; the harness only reads it.
    }

    // RunningAsDLL is the fatal-path switch.
    RunningAsDLL = true;
    cnc_jshell_set_running_as_dll(1);
    check_eq("RunningAsDLL", (long long)cnc_jshell_running_as_dll(),
             (long long)RunningAsDLL);
    RunningAsDLL = false;
    cnc_jshell_set_running_as_dll(0);
    check_eq("RunningAsDLL (false)", (long long)cnc_jshell_running_as_dll(),
             (long long)RunningAsDLL);

    delete[] rpal;

    if (failures == 0) {
        std::printf("all ok: %d checks, 0 failures\n", checks);
        return 0;
    }
    std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    return 1;
}
