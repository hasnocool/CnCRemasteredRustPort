// Differential test: REDALERT/VORTEX.CPP vs Rust (cnc_vortex), over the shared
// closure in cpp/extracted/vortex (vortexstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/vortex -isystem cpp/win32shim cpp/harness/vortex_diff.cpp cpp/extracted/vortex/vortex.cpp cpp/extracted/vortex/vortexstub.cpp rust/target/release/libcnc_vortex.a -lpthread -ldl -lm -o /tmp/cnc_vortex_diff
#define private public
#include "vortex.h"
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_vortex_new(void);
void cnc_vortex_destroy(void *);
void cnc_vortex_appear(void *, long long);
void cnc_vortex_disappear(void *);
void cnc_vortex_hide(void *);
void cnc_vortex_show(void *);
void cnc_vortex_stop(void *);
void cnc_vortex_ai(void *);
void cnc_vortex_render(void *);
void cnc_vortex_set_redraw(void *);
void cnc_vortex_setup_remap_tables(void *, int);
void cnc_vortex_snapshot(void *, long long *, int);
void cnc_vortex_record_reset(void);
void cnc_vortex_frame_set(int);
void cnc_vortex_random_set(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_bytes(const unsigned char *b, int n) {
    unsigned long long h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + b[i];
    return (long long)h;
}
static void snap_cpp(ChronalVortexClass *v, long long *out) {
    VortexStubRecord *r = CNC_VORTEX_Record_Get();
    memset(out, 0, 52 * sizeof(long long));
    if (v) {
        out[0] = v->Position; out[1] = v->AnimateDir; out[2] = v->AnimateFrame;
        out[3] = v->Animate ? 1 : 0; out[4] = v->State; out[5] = v->Active ? 1 : 0;
        out[6] = v->StartShutdown ? 1 : 0; out[7] = v->StartHiding ? 1 : 0; out[8] = v->Hidden ? 1 : 0;
        out[9] = v->Theater; out[10] = v->LastAttackFrame; out[11] = v->ZapFrame;
        out[12] = v->TargetObject; out[13] = v->TargetDistance; out[14] = v->HiddenFrame;
        out[15] = v->XDir; out[16] = v->YDir; out[17] = v->DesiredXDir; out[18] = v->DesiredYDir;
        out[19] = v->Range; out[20] = v->Speed; out[21] = v->Damage;
        out[22] = v->RenderBuffer == NULL ? 1 : 0;
        out[23] = hash_bytes(v->VortexRemapTables[0], 256);
        out[24] = v->LightningRemap[192];
    }
    out[25] = r->RandomCalls; out[26] = r->DrawStampCalls; out[27] = r->BlitCalls;
    out[28] = r->LastBlitSX; out[29] = r->LastBlitSY; out[30] = r->LastBlitDX; out[31] = r->LastBlitDY;
    out[32] = r->LastBlitW; out[33] = r->LastBlitH; out[34] = r->ToPageCalls;
    out[35] = r->MFCDCalls; out[36] = r->CCDrawShapeCalls; out[37] = r->LastShapeFrame;
    out[38] = r->SmudgeDrawCalls; out[39] = r->RedrawObjectsCalls; out[40] = r->TakeDamageCalls;
    out[41] = r->LastDamage; out[42] = r->LastDamageDist; out[43] = r->ElectricZapCalls;
    out[44] = r->SoundCalls; out[45] = r->LastSound; out[46] = r->FileReadCalls;
    out[47] = r->FileWriteCalls; out[48] = r->FlagRedrawCalls; out[49] = r->LockCalls;
    out[50] = Frame; out[51] = LogicPage == NULL ? 1 : 0;
}

static ChronalVortexClass *make_cpp(void) {
    static unsigned char buf[sizeof(ChronalVortexClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) ChronalVortexClass;
}
static void compare(const char *tag, ChronalVortexClass *cppv, void *rsv) {
    long long a[52], b[52];
    snap_cpp(cppv, a);
    memset(b, 0, sizeof(b));
    cnc_vortex_snapshot(rsv, b, 52);
    char msg[128];
    for (int i = 0; i < 52; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
int main(void) {
    // fresh ctor
    {
        CNC_VORTEX_Record_Reset(); cnc_vortex_record_reset();
        ChronalVortexClass *cvp = make_cpp(); void *rv = cnc_vortex_new();
        compare("fresh", cvp, rv);
        cnc_vortex_destroy(rv);
    }
    // appear / disappear / hide / show / stop
    {
        CNC_VORTEX_Record_Reset(); cnc_vortex_record_reset();
        CNC_VORTEX_Frame_Set(100); cnc_vortex_frame_set(100);
        ChronalVortexClass *cvp = make_cpp(); void *rv = cnc_vortex_new();
        cvp->Appear(0x00020003); cnc_vortex_appear(rv, 0x00020003);
        compare("appear", cvp, rv);
        cvp->Hide(); cnc_vortex_hide(rv);
        compare("hide", cvp, rv);
        cvp->Show(); cnc_vortex_show(rv);
        compare("show", cvp, rv);
        cvp->Stop(); cnc_vortex_stop(rv);
        compare("stop", cvp, rv);
        cvp->Disappear(); cnc_vortex_disappear(rv);
        compare("disappear", cvp, rv);
        cnc_vortex_destroy(rv);
    }
    // AI frames with scripted random
    {
        CNC_VORTEX_Record_Reset(); cnc_vortex_record_reset();
        ChronalVortexClass *cvp = make_cpp(); void *rv = cnc_vortex_new();
        cvp->Appear(0x00050007); cnc_vortex_appear(rv, 0x00050007);
        for (int f = 0; f < 6; f++) {
            CNC_VORTEX_Frame_Set(1000 + f * 7); cnc_vortex_frame_set(1000 + f * 7);
            CNC_VORTEX_Random_Set(42); cnc_vortex_random_set(42);
            cvp->AI(); cnc_vortex_ai(rv);
            char tag[32]; snprintf(tag, sizeof(tag), "ai%d", f);
            compare(tag, cvp, rv);
        }
        cnc_vortex_destroy(rv);
    }
    // setup remap tables per theater
    {
        CNC_VORTEX_Record_Reset(); cnc_vortex_record_reset();
        ChronalVortexClass *cvp = make_cpp(); void *rv = cnc_vortex_new();
        cvp->Setup_Remap_Tables(THEATER_TEMPERATE); cnc_vortex_setup_remap_tables(rv, THEATER_TEMPERATE);
        compare("remap-temperate", cvp, rv);
        cvp->Setup_Remap_Tables(THEATER_DESERT); cnc_vortex_setup_remap_tables(rv, THEATER_DESERT);
        compare("remap-desert", cvp, rv);
        cnc_vortex_destroy(rv);
    }
    // render + set redraw (no LogicPage: null-buffer paths)
    {
        CNC_VORTEX_Record_Reset(); cnc_vortex_record_reset();
        ChronalVortexClass *cvp = make_cpp(); void *rv = cnc_vortex_new();
        cvp->Appear(0x00010001); cnc_vortex_appear(rv, 0x00010001);
        cvp->Render(); cnc_vortex_render(rv);
        compare("render", cvp, rv);
        cvp->Set_Redraw(); cnc_vortex_set_redraw(rv);
        compare("setredraw", cvp, rv);
        cnc_vortex_destroy(rv);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
