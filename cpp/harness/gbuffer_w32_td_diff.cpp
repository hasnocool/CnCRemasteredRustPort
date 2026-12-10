// Differential test: TIBERIANDAWN/WIN32LIB/GBUFFER.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/gbuffer_w32_td -isystem cpp/win32shim \
//   cpp/harness/gbuffer_w32_td_diff.cpp cpp/extracted/gbuffer_w32_td/gbuffer.cpp \
//   cpp/extracted/gbuffer_w32_td/gbufferstub.cpp \
//   rust/target/release/libcnc_gbuffer_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_gbuffer_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "gbuffer_w32_td.h"
extern int TotalLocks;
extern BOOL AllowHardwareBlitFills;
extern "C" {
void *cnc_gbuffer_w32_td_new_user(int, int, void *, long);
void *cnc_gbuffer_w32_td_new_buffer(int, int, void *);
void *cnc_gbuffer_w32_td_new_flags(int, int, unsigned int);
void cnc_gbuffer_w32_td_destroy(void *);
void *cnc_gbuffer_w32_td_new_viewport(void *, int, int, int, int);
int cnc_gbuffer_w32_td_vp_change(void *, int, int, int, int);
int cnc_gbuffer_w32_td_gb_lock(void *);
int cnc_gbuffer_w32_td_gb_unlock(void *);
int cnc_gbuffer_w32_td_vp_lock(void *);
int cnc_gbuffer_w32_td_vp_unlock(void *);
void cnc_gbuffer_w32_td_gb_uninit(void *);
void cnc_gbuffer_w32_td_attach_dd_surface(void *, void *);
long cnc_gbuffer_w32_td_dd_blit(void *, void *, int, int, int, int, int, int, int);
void *cnc_gbuffer_w32_td_set_logic_page_ptr(void *);
void *cnc_gbuffer_w32_td_set_logic_page_ref(void *);
void *cnc_gbuffer_w32_td_logic_page(void);
int cnc_gbuffer_w32_td_total_locks(void);
int cnc_gbuffer_w32_td_allow_hardware_blit_fills(void);
void *cnc_gbuffer_w32_td_palette_surface(void);
void *cnc_gbuffer_w32_td_focus_loss_function(void);
void cnc_gbuffer_w32_td_set_focus_loss_function(void *);
void cnc_gbuffer_w32_td_reset(void);
void cnc_gbuffer_w32_td_set_game_in_focus(int);
void cnc_gbuffer_w32_td_set_lock_result(long);
void cnc_gbuffer_w32_td_set_unlock_result(long);
void cnc_gbuffer_w32_td_set_blt_result(long);
void cnc_gbuffer_w32_td_set_surface_ptr(void *);
void cnc_gbuffer_w32_td_set_pitch(long);
int cnc_gbuffer_w32_td_create_calls(void);
int cnc_gbuffer_w32_td_add_calls(void);
int cnc_gbuffer_w32_td_remove_calls(void);
int cnc_gbuffer_w32_td_restore_calls(void);
int cnc_gbuffer_w32_td_surface_lock_calls(void);
int cnc_gbuffer_w32_td_surface_unlock_calls(void);
int cnc_gbuffer_w32_td_blt_calls(void);
unsigned long cnc_gbuffer_w32_td_blt_flags(void);
int cnc_gbuffer_w32_td_release_calls(void);
int cnc_gbuffer_w32_td_attach_surface_calls(void);
int cnc_gbuffer_w32_td_block_calls(void);
int cnc_gbuffer_w32_td_unblock_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static long focus_calls = 0;
static void count_focus(void) { focus_calls++; }
int main() {
    char buf[640];
    static unsigned char backing[64000];
    std::memset(backing, 0, sizeof backing);

    // User-buffer init + attach/clamp/change both sides.
    CNC_GBUFFER_W32_TD_Reset();
    GraphicBufferClass cpp_gb(320, 200, backing, 64000);
    std::snprintf(buf, sizeof buf, "cpp userinit W=%d H=%d Size=%ld Alloc=%d Off=%ld IsDD=%d GB=%d", cpp_gb.Width, cpp_gb.Height, cpp_gb.Size, (int)cpp_gb.Allocated, cpp_gb.Offset, (int)cpp_gb.IsDirectDraw, cpp_gb.GraphicBuff == &cpp_gb);
    CHECK(cpp_gb.Width == 320 && cpp_gb.Height == 200 && cpp_gb.Size == 64000 && cpp_gb.Allocated == FALSE && cpp_gb.Offset == (long)backing && cpp_gb.IsDirectDraw == FALSE && cpp_gb.GraphicBuff == &cpp_gb, buf);
    GraphicViewPortClass cpp_vp(&cpp_gb, 10, 20, 50, 40);
    std::snprintf(buf, sizeof buf, "cpp vp X=%d Y=%d W=%d H=%d XAdd=%d Off=%ld", cpp_vp.XPos, cpp_vp.YPos, cpp_vp.Width, cpp_vp.Height, cpp_vp.XAdd, cpp_vp.Offset);
    CHECK(cpp_vp.XPos == 10 && cpp_vp.YPos == 20 && cpp_vp.Width == 50 && cpp_vp.Height == 40 && cpp_vp.XAdd == 270 && cpp_vp.Offset == (long)backing + 320 * 20 + 10, buf);
    GraphicViewPortClass cpp_vp2(&cpp_gb, -5, 9999, 9999, 9999);
    CHECK(cpp_vp2.XPos == 0 && cpp_vp2.YPos == 199 && cpp_vp2.Width == 320 && cpp_vp2.Height == 1, "cpp vp clamp");
    CHECK(cpp_gb.Change(1, 1, 10, 10) == FALSE && cpp_gb.Width == 320, "cpp Change on buffer refused");
    CHECK(cpp_vp.Change(5, 5, 100, 100) == TRUE && cpp_vp.XPos == 5 && cpp_vp.Width == 100 && cpp_vp.XAdd == 220, "cpp Change reattach");

    cnc_gbuffer_w32_td_reset();
    void *rs_gb = cnc_gbuffer_w32_td_new_user(320, 200, backing, 64000);
    GraphicBufferClass *rg = (GraphicBufferClass *)rs_gb;
    std::snprintf(buf, sizeof buf, "rs userinit W=%d H=%d Size=%ld Alloc=%d Off=%ld IsDD=%d GB=%d", rg->Width, rg->Height, rg->Size, (int)rg->Allocated, rg->Offset, (int)rg->IsDirectDraw, rg->GraphicBuff == rg);
    CHECK(rg->Width == 320 && rg->Height == 200 && rg->Size == 64000 && rg->Allocated == FALSE && rg->Offset == (long)backing && rg->IsDirectDraw == FALSE && rg->GraphicBuff == rg, buf);
    void *rs_vp = cnc_gbuffer_w32_td_new_viewport(rs_gb, 10, 20, 50, 40);
    GraphicViewPortClass *rv = (GraphicViewPortClass *)rs_vp;
    CHECK(rv->XPos == 10 && rv->YPos == 20 && rv->Width == 50 && rv->Height == 40 && rv->XAdd == 270 && rv->Offset == (long)backing + 320 * 20 + 10, "rs vp attach");
    void *rs_vp2 = cnc_gbuffer_w32_td_new_viewport(rs_gb, -5, 9999, 9999, 9999);
    GraphicViewPortClass *rv2 = (GraphicViewPortClass *)rs_vp2;
    CHECK(rv2->XPos == 0 && rv2->YPos == 199 && rv2->Width == 320 && rv2->Height == 1, "rs vp clamp");
    CHECK(cnc_gbuffer_w32_td_vp_change(rs_gb, 1, 1, 10, 10) == 0 && rg->Width == 320, "rs Change on buffer refused");
    CHECK(cnc_gbuffer_w32_td_vp_change(rs_vp, 5, 5, 100, 100) == 1 && rv->XPos == 5 && rv->Width == 100 && rv->XAdd == 220, "rs Change reattach");

    // Logic page both overloads.
    CNC_GBUFFER_W32_TD_Reset();
    CHECK(LogicPage == nullptr && Set_Logic_Page(&cpp_vp) == nullptr && LogicPage == &cpp_vp, "cpp Set_Logic_Page ptr");
    GraphicViewPortClass cpp_vp3(&cpp_gb, 1, 1, 8, 8);
    CHECK(Set_Logic_Page(cpp_vp3) == &cpp_vp && LogicPage == &cpp_vp3, "cpp Set_Logic_Page ref");
    cnc_gbuffer_w32_td_reset();
    CHECK(cnc_gbuffer_w32_td_logic_page() == nullptr && cnc_gbuffer_w32_td_set_logic_page_ptr(rs_vp) == nullptr && cnc_gbuffer_w32_td_logic_page() == rs_vp, "rs Set_Logic_Page ptr");
    void *rs_vp3 = cnc_gbuffer_w32_td_new_viewport(rs_gb, 1, 1, 8, 8);
    CHECK(cnc_gbuffer_w32_td_set_logic_page_ref(rs_vp3) == rs_vp && cnc_gbuffer_w32_td_logic_page() == rs_vp3, "rs Set_Logic_Page ref");
    CHECK(AllowHardwareBlitFills == TRUE && cnc_gbuffer_w32_td_allow_hardware_blit_fills() == 1, "AllowHardwareBlitFills initial TRUE both");

    // DD visible init + lock cycle both sides.
    CNC_GBUFFER_W32_TD_Reset();
    CNC_GBUFFER_W32_TD_SetSurfacePtr((void *)(uintptr_t)0x5000);
    CNC_GBUFFER_W32_TD_SetPitch(999);
    GraphicBufferClass cpp_dd(320, 200, GBC_VISIBLE);
    std::snprintf(buf, sizeof buf, "cpp DDinit IsDD=%d Off=%ld Lock=%d Alloc=%d desc(size=%lu flags=%lu caps=%lu) pal=%d create=%d add=%d", (int)cpp_dd.IsDirectDraw, cpp_dd.Offset, cpp_dd.LockCount, (int)cpp_dd.Allocated, cpp_dd.VideoSurfaceDescription.dwSize, cpp_dd.VideoSurfaceDescription.dwFlags, cpp_dd.VideoSurfaceDescription.ddsCaps.dwCaps, PaletteSurface == cpp_dd.VideoSurfacePtr, CNC_GBUFFER_W32_TD_CreateCalls(), CNC_GBUFFER_W32_TD_AddCalls());
    CHECK(cpp_dd.IsDirectDraw == TRUE && cpp_dd.Offset == 0 && cpp_dd.LockCount == 0 && cpp_dd.Allocated == FALSE && cpp_dd.VideoSurfacePtr != nullptr && PaletteSurface == cpp_dd.VideoSurfacePtr, buf);
    CHECK(cpp_dd.VideoSurfaceDescription.dwSize == sizeof(DDSURFACEDESC) && cpp_dd.VideoSurfaceDescription.dwFlags == DDSD_CAPS && cpp_dd.VideoSurfaceDescription.ddsCaps.dwCaps == (DDSCAPS_PRIMARYSURFACE | DDSCAPS_MODEX) && CNC_GBUFFER_W32_TD_CreateCalls() == 1 && CNC_GBUFFER_W32_TD_AddCalls() == 1, buf);
    int cpp_l1 = cpp_dd.Lock();
    int cpp_l2 = cpp_dd.Lock();
    int cpp_u1 = cpp_dd.Unlock();
    int cpp_u2 = cpp_dd.Unlock();
    int cpp_u3 = cpp_dd.Unlock();
    std::snprintf(buf, sizeof buf, "cpp DDlock l=%d,%d u=%d,%d,%d lockcount=%d total=%d off=%ld pitch=%ld block=%d unblock=%d slock=%d sunlock=%d", cpp_l1, cpp_l2, cpp_u1, cpp_u2, cpp_u3, cpp_dd.LockCount, TotalLocks, cpp_dd.Offset, cpp_dd.Pitch, CNC_GBUFFER_W32_TD_BlockCalls(), CNC_GBUFFER_W32_TD_UnblockCalls(), CNC_GBUFFER_W32_TD_SurfaceLockCalls(), CNC_GBUFFER_W32_TD_SurfaceUnlockCalls());
    CHECK(cpp_l1 == TRUE && cpp_l2 == TRUE && cpp_u1 == TRUE && cpp_u2 == TRUE && cpp_u3 == TRUE && cpp_dd.LockCount == 0 && TotalLocks == 1 && cpp_dd.Offset == 0 && cpp_dd.Pitch == 999 - 320, buf);
    CHECK(CNC_GBUFFER_W32_TD_SurfaceLockCalls() == 1 && CNC_GBUFFER_W32_TD_SurfaceUnlockCalls() == 1, buf);
    cpp_dd.Un_Init();
    CHECK(CNC_GBUFFER_W32_TD_RemoveCalls() == 1 && CNC_GBUFFER_W32_TD_ReleaseCalls() == 1 && cpp_dd.VideoSurfacePtr == nullptr, "cpp Un_Init releases surface");

    cnc_gbuffer_w32_td_reset();
    cnc_gbuffer_w32_td_set_surface_ptr((void *)(uintptr_t)0x5000);
    cnc_gbuffer_w32_td_set_pitch(999);
    void *rs_dd = cnc_gbuffer_w32_td_new_flags(320, 200, GBC_VISIBLE);
    GraphicBufferClass *rd = (GraphicBufferClass *)rs_dd;
    std::snprintf(buf, sizeof buf, "rs DDinit IsDD=%d desc(flags=%lu caps=%lu) pal=%d create=%d add=%d", (int)rd->IsDirectDraw, rd->VideoSurfaceDescription.dwFlags, rd->VideoSurfaceDescription.ddsCaps.dwCaps, cnc_gbuffer_w32_td_palette_surface() == (void *)rd->VideoSurfacePtr, cnc_gbuffer_w32_td_create_calls(), cnc_gbuffer_w32_td_add_calls());
    CHECK(rd->IsDirectDraw == TRUE && rd->Offset == 0 && rd->LockCount == 0 && rd->Allocated == FALSE && rd->VideoSurfacePtr != nullptr && cnc_gbuffer_w32_td_palette_surface() == (void *)rd->VideoSurfacePtr, buf);
    CHECK(rd->VideoSurfaceDescription.dwSize == sizeof(DDSURFACEDESC) && rd->VideoSurfaceDescription.dwFlags == DDSD_CAPS && rd->VideoSurfaceDescription.ddsCaps.dwCaps == (DDSCAPS_PRIMARYSURFACE | DDSCAPS_MODEX) && cnc_gbuffer_w32_td_create_calls() == 1 && cnc_gbuffer_w32_td_add_calls() == 1, buf);
    int rs_l1 = cnc_gbuffer_w32_td_gb_lock(rs_dd);
    int rs_l2 = cnc_gbuffer_w32_td_gb_lock(rs_dd);
    int rs_u1 = cnc_gbuffer_w32_td_gb_unlock(rs_dd);
    long rs_pitch_mid = rd->Pitch;
    long rs_off_mid = rd->Offset;
    int rs_u2 = cnc_gbuffer_w32_td_gb_unlock(rs_dd);
    int rs_u3 = cnc_gbuffer_w32_td_gb_unlock(rs_dd);
    std::snprintf(buf, sizeof buf, "rs DDlock l=%d,%d u=%d,%d,%d lockcount=%d total=%d off=%ld pitch=%ld block=%d unblock=%d slock=%d sunlock=%d", rs_l1, rs_l2, rs_u1, rs_u2, rs_u3, rd->LockCount, cnc_gbuffer_w32_td_total_locks(), rd->Offset, rd->Pitch, cnc_gbuffer_w32_td_block_calls(), cnc_gbuffer_w32_td_unblock_calls(), cnc_gbuffer_w32_td_surface_lock_calls(), cnc_gbuffer_w32_td_surface_unlock_calls());
    CHECK(rs_l1 == 1 && rs_l2 == 1 && rs_u1 == 1 && rs_u2 == 1 && rs_u3 == 1 && rd->LockCount == 0 && cnc_gbuffer_w32_td_total_locks() == 1 && rd->Offset == 0 && rd->Pitch == 999 - 320 && rs_pitch_mid == 999 - 320 && rs_off_mid == 0x5000, buf);
    CHECK(cnc_gbuffer_w32_td_surface_lock_calls() == 1 && cnc_gbuffer_w32_td_surface_unlock_calls() == 1, buf);
    cnc_gbuffer_w32_td_gb_uninit(rs_dd);
    CHECK(cnc_gbuffer_w32_td_remove_calls() == 1 && cnc_gbuffer_w32_td_release_calls() == 1 && rd->VideoSurfacePtr == nullptr, "rs Un_Init releases surface");

    // Non-visible DD init both sides.
    CNC_GBUFFER_W32_TD_Reset();
    GraphicBufferClass cpp_off(100, 50, GBC_VIDEOMEM);
    CHECK(cpp_off.VideoSurfaceDescription.ddsCaps.dwCaps == DDSCAPS_OFFSCREENPLAIN && cpp_off.VideoSurfaceDescription.dwFlags == (DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH) && cpp_off.VideoSurfaceDescription.dwHeight == 50 && cpp_off.VideoSurfaceDescription.dwWidth == 100 && PaletteSurface == nullptr, "cpp DD nonvisible desc");
    cnc_gbuffer_w32_td_reset();
    void *rs_off = cnc_gbuffer_w32_td_new_flags(100, 50, GBC_VIDEOMEM);
    GraphicBufferClass *ro = (GraphicBufferClass *)rs_off;
    CHECK(ro->VideoSurfaceDescription.ddsCaps.dwCaps == DDSCAPS_OFFSCREENPLAIN && ro->VideoSurfaceDescription.dwFlags == (DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH) && ro->VideoSurfaceDescription.dwHeight == 50 && ro->VideoSurfaceDescription.dwWidth == 100 && cnc_gbuffer_w32_td_palette_surface() == nullptr, "rs DD nonvisible desc");

    // Lock failures: no focus, null surface, surface lost.
    CNC_GBUFFER_W32_TD_Reset();
    CNC_GBUFFER_W32_TD_SetSurfacePtr((void *)(uintptr_t)0x6000);
    CNC_GBUFFER_W32_TD_SetPitch(320);
    GraphicBufferClass cpp_fl(320, 200, GBC_VISIBLE);
    CNC_GBUFFER_W32_TD_SetGameInFocus(0);
    int blocks_before = CNC_GBUFFER_W32_TD_BlockCalls();
    int cpp_nf = cpp_fl.Lock();
    CHECK(cpp_nf == FALSE && CNC_GBUFFER_W32_TD_BlockCalls() == blocks_before, "cpp Lock no-focus fails without block");
    CNC_GBUFFER_W32_TD_SetGameInFocus(1);
    LPDIRECTDRAWSURFACE saved = cpp_fl.VideoSurfacePtr;
    cpp_fl.VideoSurfacePtr = nullptr;
    CHECK(cpp_fl.Lock() == FALSE, "cpp Lock null surface fails");
    cpp_fl.VideoSurfacePtr = saved;
    focus_calls = 0;
    Gbuffer_Focus_Loss_Function = count_focus;
    CNC_GBUFFER_W32_TD_SetLockResult(DDERR_SURFACELOST);
    int restores_before = CNC_GBUFFER_W32_TD_RestoreCalls();
    int cpp_lost = cpp_fl.Lock();
    std::snprintf(buf, sizeof buf, "cpp surface-lost lock=%d focus=%ld restores=%d->%d", cpp_lost, focus_calls, restores_before, CNC_GBUFFER_W32_TD_RestoreCalls());
    CHECK(cpp_lost == FALSE && focus_calls == 2 && CNC_GBUFFER_W32_TD_RestoreCalls() == restores_before + 2 && cpp_fl.LockCount == 0, buf);
    CNC_GBUFFER_W32_TD_SetLockResult(DD_OK);
    CHECK(cpp_fl.Lock() == TRUE && cpp_fl.Unlock() == TRUE, "cpp Lock recovers after restore result reset");
    Gbuffer_Focus_Loss_Function = nullptr;

    cnc_gbuffer_w32_td_reset();
    cnc_gbuffer_w32_td_set_surface_ptr((void *)(uintptr_t)0x6000);
    cnc_gbuffer_w32_td_set_pitch(320);
    void *rs_fl = cnc_gbuffer_w32_td_new_flags(320, 200, GBC_VISIBLE);
    GraphicBufferClass *rf = (GraphicBufferClass *)rs_fl;
    cnc_gbuffer_w32_td_set_game_in_focus(0);
    int rblocks = cnc_gbuffer_w32_td_block_calls();
    CHECK(cnc_gbuffer_w32_td_gb_lock(rs_fl) == 0 && cnc_gbuffer_w32_td_block_calls() == rblocks, "rs Lock no-focus fails without block");
    cnc_gbuffer_w32_td_set_game_in_focus(1);
    void *rsaved = (void *)rf->VideoSurfacePtr;
    rf->VideoSurfacePtr = nullptr;
    CHECK(cnc_gbuffer_w32_td_gb_lock(rs_fl) == 0, "rs Lock null surface fails");
    rf->VideoSurfacePtr = (DirectDrawSurfaceStub *)rsaved;
    focus_calls = 0;
    cnc_gbuffer_w32_td_set_focus_loss_function((void *)(uintptr_t)&count_focus);
    cnc_gbuffer_w32_td_set_lock_result(DDERR_SURFACELOST);
    int rrestores = cnc_gbuffer_w32_td_restore_calls();
    int rs_lost = cnc_gbuffer_w32_td_gb_lock(rs_fl);
    std::snprintf(buf, sizeof buf, "rs surface-lost lock=%d focus=%ld restores=%d->%d", rs_lost, focus_calls, rrestores, cnc_gbuffer_w32_td_restore_calls());
    CHECK(rs_lost == 0 && focus_calls == 2 && cnc_gbuffer_w32_td_restore_calls() == rrestores + 2 && rf->LockCount == 0, buf);
    cnc_gbuffer_w32_td_set_lock_result(0);
    CHECK(cnc_gbuffer_w32_td_gb_lock(rs_fl) == 1 && cnc_gbuffer_w32_td_gb_unlock(rs_fl) == 1, "rs Lock recovers after reset");

    // Viewport Lock/Unlock inline + DD blit both sides.
    CNC_GBUFFER_W32_TD_Reset();
    CNC_GBUFFER_W32_TD_SetSurfacePtr((void *)(uintptr_t)0x7000);
    CNC_GBUFFER_W32_TD_SetPitch(999);
    GraphicBufferClass cpp_bgb(320, 200, GBC_VISIBLE);
    GraphicViewPortClass cpp_bvp(&cpp_bgb, 10, 20, 50, 40);
    int cpp_vl = cpp_bvp.Lock();
    long cpp_voff = cpp_bvp.Offset;
    int cpp_vu = cpp_bvp.Unlock();
    std::snprintf(buf, sizeof buf, "cpp vp lock=%d off=%ld unlock=%d gbcount=%d vpoff0=%ld", cpp_vl, cpp_voff, cpp_vu, cpp_bgb.LockCount, cpp_bvp.Offset);
    CHECK(cpp_vl == TRUE && cpp_voff == 0x7000 + (320 + 679) * 20 + 10 && cpp_vu == TRUE && cpp_bgb.LockCount == 0 && cpp_bvp.Offset == 0, buf);
    GraphicBufferClass cpp_bgb2(320, 200, GBC_VISIBLE);
    GraphicViewPortClass cpp_dest(&cpp_bgb2, 0, 0, 320, 200);
    HRESULT cpp_brc = cpp_bvp.DD_Linear_Blit_To_Linear(cpp_dest, 1, 2, 3, 4, 10, 20, TRUE);
    std::snprintf(buf, sizeof buf, "cpp blit rc=%ld calls=%d flags=%lu", (long)cpp_brc, CNC_GBUFFER_W32_TD_BltCalls(), CNC_GBUFFER_W32_TD_BltFlags());
    CHECK(cpp_brc == DD_OK && CNC_GBUFFER_W32_TD_BltCalls() == 1 && CNC_GBUFFER_W32_TD_BltFlags() == (DDBLT_KEYSRC | DDBLT_WAIT | DDBLT_ASYNC), buf);
    CHECK(CNC_GBUFFER_W32_TD_BltDestLeft() == 3 && CNC_GBUFFER_W32_TD_BltDestTop() == 4 && CNC_GBUFFER_W32_TD_BltDestRight() == 13 && CNC_GBUFFER_W32_TD_BltDestBottom() == 24 && CNC_GBUFFER_W32_TD_BltSrcLeft() == 1 && CNC_GBUFFER_W32_TD_BltSrcTop() == 2 && CNC_GBUFFER_W32_TD_BltSrcRight() == 11 && CNC_GBUFFER_W32_TD_BltSrcBottom() == 22, "cpp blit rects");

    cnc_gbuffer_w32_td_reset();
    cnc_gbuffer_w32_td_set_surface_ptr((void *)(uintptr_t)0x7000);
    cnc_gbuffer_w32_td_set_pitch(999);
    void *rs_bgb = cnc_gbuffer_w32_td_new_flags(320, 200, GBC_VISIBLE);
    void *rs_bvp = cnc_gbuffer_w32_td_new_viewport(rs_bgb, 10, 20, 50, 40);
    GraphicBufferClass *rbg = (GraphicBufferClass *)rs_bgb;
    GraphicViewPortClass *rbv = (GraphicViewPortClass *)rs_bvp;
    int rs_vl = cnc_gbuffer_w32_td_vp_lock(rs_bvp);
    long rs_voff = rbv->Offset;
    int rs_vu = cnc_gbuffer_w32_td_vp_unlock(rs_bvp);
    std::snprintf(buf, sizeof buf, "rs vp lock=%d off=%ld unlock=%d gbcount=%d vpoff0=%ld", rs_vl, rs_voff, rs_vu, rbg->LockCount, rbv->Offset);
    CHECK(rs_vl == 1 && rs_voff == 0x7000 + (320 + 679) * 20 + 10 && rs_vu == 1 && rbg->LockCount == 0 && rbv->Offset == 0, buf);
    void *rs_bgb2 = cnc_gbuffer_w32_td_new_flags(320, 200, GBC_VISIBLE);
    void *rs_dest = cnc_gbuffer_w32_td_new_viewport(rs_bgb2, 0, 0, 320, 200);
    long rs_brc = cnc_gbuffer_w32_td_dd_blit(rs_bvp, rs_dest, 1, 2, 3, 4, 10, 20, 1);
    std::snprintf(buf, sizeof buf, "rs blit rc=%ld calls=%d flags=%lu", rs_brc, cnc_gbuffer_w32_td_blt_calls(), cnc_gbuffer_w32_td_blt_flags());
    CHECK(rs_brc == 0 && cnc_gbuffer_w32_td_blt_calls() == 1 && cnc_gbuffer_w32_td_blt_flags() == (DDBLT_KEYSRC | DDBLT_WAIT | DDBLT_ASYNC), buf);

    // Attach_DD_Surface both sides.
    cpp_bgb.Attach_DD_Surface(&cpp_bgb2);
    CHECK(CNC_GBUFFER_W32_TD_AttachSurfaceCalls() == 1, "cpp Attach_DD_Surface recorder");
    cnc_gbuffer_w32_td_attach_dd_surface(rs_bgb, rs_bgb2);
    CHECK(cnc_gbuffer_w32_td_attach_surface_calls() == 1, "rs Attach_DD_Surface recorder");
    std::printf("gbuffer_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
