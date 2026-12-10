// Differential test: REDALERT/MCI.CPP vs Rust (cnc_mci), over the
// shared closure in cpp/extracted/mci (mcistub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mci -isystem cpp/win32shim cpp/harness/mci_diff.cpp cpp/extracted/mci/mci.cpp cpp/extracted/mci/mcistub.cpp rust/target/release/libcnc_mci.a -lpthread -ldl -lm -o /tmp/cnc_mci_diff
#include "mci.h"
#include <cstdio>
#include <cstdint>
#include <cstring>
extern "C" {
void *cnc_mci_new(void);
void cnc_mci_destroy(void *);
unsigned int cnc_mci_get_device_count(void *);
int cnc_mci_get_device_name(void *, unsigned int, char *);
int cnc_mci_get_product_name(void *, unsigned int, char *);
unsigned int cnc_mci_open_device(void *, char const *);
void cnc_mci_close_device(void *, unsigned int);
void *cnc_mci_new_device(void);
void cnc_mci_destroy_device(void *);
int cnc_mci_get_device_description(void *, char const *, void *);
int cnc_mci_get_capability(void *, unsigned int, unsigned long, unsigned long *);
char const *cnc_mci_get_device_type_name(void *, unsigned long);
int cnc_mci_enumerate_devices(void *, void *, void *);
void cnc_mci_snapshot(long long *, int);
void cnc_mci_device_snapshot(void *, long long *, int);
void cnc_mci_record_reset(void);
void cnc_mci_sysinfo_set(int, unsigned int);
void cnc_mci_info_set(int, char const *);
void cnc_mci_open_set(int, unsigned int);
void cnc_mci_close_set(int);
void cnc_mci_caps_set(int, unsigned int, unsigned long);
void cnc_mci_device_name_set(int, char const *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static void snap_record_cpp(long long *out) {
    McistubRecord *r = CNC_MCI_Record_Get();
    memset(out, 0, 28 * sizeof(long long));
    out[0] = r->SendCalls; out[1] = r->LastDevice; out[2] = r->LastCommand;
    out[3] = (long long)r->LastFlags; out[4] = r->LastParam != 0 ? 1 : 0;
    out[5] = r->SysinfoResult; out[6] = r->SysinfoCount;
    out[7] = r->SysinfoNumber; out[8] = (long long)r->SysinfoRetSize;
    out[9] = r->InfoResult; out[10] = hash_cstr(r->ProductName);
    out[11] = r->OpenResult; out[12] = r->OpenDeviceID;
    out[13] = r->CloseResult; out[14] = r->CapsResult; out[15] = r->CapsCalls;
    for (int i = 0; i < 9; i++) out[16 + i] = (long long)r->CapsValues[1 + i];
    out[25] = hash_cstr(r->DeviceNames[0]);
    out[26] = hash_cstr(r->DeviceNames[1]);
    out[27] = hash_cstr(r->DeviceNames[2]);
}
static void snap_device_cpp(MCIDevice *d, long long *out) {
    memset(out, 0, 11 * sizeof(long long));
    if (!d) return;
    out[0] = hash_cstr(d->name);
    out[1] = hash_cstr(d->description);
    out[2] = (long long)d->type;
    out[3] = d->canEject; out[4] = d->canPlay; out[5] = d->canRecord;
    out[6] = d->canSave; out[7] = d->usesDevElem; out[8] = d->hasAudio;
    out[9] = d->hasVideo; out[10] = d->reqElemFile;
}
static void compare_record(const char *tag) {
    long long a[28], b[28];
    snap_record_cpp(a);
    memset(b, 0, sizeof(b));
    cnc_mci_snapshot(b, 28);
    char msg[160];
    for (int i = 0; i < 28; i++) {
        snprintf(msg, sizeof(msg), "%s record[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void compare_device(const char *tag, MCIDevice *cd, void *rd) {
    long long a[11], b[11];
    snap_device_cpp(cd, a);
    memset(b, 0, sizeof(b));
    cnc_mci_device_snapshot(rd, b, 11);
    char msg[160];
    for (int i = 0; i < 11; i++) {
        snprintf(msg, sizeof(msg), "%s device[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MCI_Record_Reset();
    cnc_mci_record_reset();
}
struct EnumCtx {
    char names[8][64];
    int count;
    int stop_after; // 0 = never, else break when count reaches this
};
static bool enum_cb(MCIDevice *d, void *ctx) {
    EnumCtx *c = (EnumCtx *)ctx;
    if (c->count < 8) {
        strncpy(c->names[c->count], d->name, 63);
        c->names[c->count][63] = 0;
    }
    c->count++;
    return !(c->stop_after && c->count >= c->stop_after);
}
int main(void) {
    // device count / name / product name, ok and fail
    {
        reset_both();
        MCI cm; void *rm = cnc_mci_new();
        CNC_MCI_Sysinfo_Set(0, 3); cnc_mci_sysinfo_set(0, 3);
        CNC_MCI_DeviceName_Set(1, "mpegvideo"); cnc_mci_device_name_set(1, "mpegvideo");
        CNC_MCI_DeviceName_Set(2, "avivideo"); cnc_mci_device_name_set(2, "avivideo");
        CHECK(cm.GetDeviceCount() == 3, "count-cpp");
        CHECK(cnc_mci_get_device_count(rm) == 3, "count-rust");
        compare_record("count");

        char b1[64], b2[64];
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        CHECK(cm.GetDeviceName(2, b1) == true, "name-cpp");
        CHECK(cnc_mci_get_device_name(rm, 2, b2) == 1, "name-rust");
        CHECK(strcmp(b1, "avivideo") == 0 && strcmp(b1, b2) == 0, "name-buf");
        compare_record("name");

        CNC_MCI_Info_Set(0, "Super Product"); cnc_mci_info_set(0, "Super Product");
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        CHECK(cm.GetProductName(55, b1) == true, "prod-cpp");
        CHECK(cnc_mci_get_product_name(rm, 55, b2) == 1, "prod-rust");
        CHECK(strcmp(b1, "Super Product") == 0 && strcmp(b1, b2) == 0, "prod-buf");
        compare_record("product");

        CNC_MCI_Sysinfo_Set(7, 0); cnc_mci_sysinfo_set(7, 0);
        CHECK(cm.GetDeviceCount() == 0, "countfail-cpp");
        CHECK(cnc_mci_get_device_count(rm) == 0, "countfail-rust");
        memset(b1, 0, sizeof(b1)); memset(b2, 0, sizeof(b2));
        CHECK(cm.GetDeviceName(1, b1) == false, "namefail-cpp");
        CHECK(cnc_mci_get_device_name(rm, 1, b2) == 0, "namefail-rust");
        CNC_MCI_Info_Set(8, "Super Product"); cnc_mci_info_set(8, "Super Product");
        CHECK(cm.GetProductName(55, b1) == false, "prodfail-cpp");
        CHECK(cnc_mci_get_product_name(rm, 55, b2) == 0, "prodfail-rust");
        compare_record("failures");
        cnc_mci_destroy(rm);
    }
    // open / close / capability
    {
        reset_both();
        MCI cm; void *rm = cnc_mci_new();
        CNC_MCI_Open_Set(0, 55); cnc_mci_open_set(0, 55);
        CHECK(cm.OpenDevice("mpegvideo") == 55, "open-cpp");
        CHECK(cnc_mci_open_device(rm, "mpegvideo") == 55, "open-rust");
        compare_record("open");
        CNC_MCI_Open_Set(4, 55); cnc_mci_open_set(4, 55);
        CHECK(cm.OpenDevice("mpegvideo") == 0, "openfail-cpp");
        CHECK(cnc_mci_open_device(rm, "mpegvideo") == 0, "openfail-rust");
        compare_record("open-fail");

        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_CAN_PLAY, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_CAN_PLAY, 1);
        unsigned long r1 = 999, r2 = 999;
        CHECK(cm.GetCapability(55, MCI_GETDEVCAPS_CAN_PLAY, &r1) == true, "cap-cpp");
        CHECK(cnc_mci_get_capability(rm, 55, MCI_GETDEVCAPS_CAN_PLAY, &r2) == 1, "cap-rust");
        CHECK(r1 == 1 && r1 == r2, "cap-val");
        CNC_MCI_Caps_Set(6, MCI_GETDEVCAPS_CAN_PLAY, 1); cnc_mci_caps_set(6, MCI_GETDEVCAPS_CAN_PLAY, 1);
        CHECK(cm.GetCapability(55, MCI_GETDEVCAPS_CAN_PLAY, &r1) == false, "capfail-cpp");
        CHECK(cnc_mci_get_capability(rm, 55, MCI_GETDEVCAPS_CAN_PLAY, &r2) == 0, "capfail-rust");
        CHECK(r1 == 1 && r1 == r2, "capfail-untouched");
        compare_record("caps");

        CNC_MCI_Close_Set(0); cnc_mci_close_set(0);
        int sends_before = CNC_MCI_Record_Get()->SendCalls;
        cm.CloseDevice(0); cnc_mci_close_device(rm, 0);
        CHECK(CNC_MCI_Record_Get()->SendCalls == sends_before, "close0-nosend");
        cm.CloseDevice(55); cnc_mci_close_device(rm, 55);
        compare_record("close");
        cnc_mci_destroy(rm);
    }
    // device type names
    {
        reset_both();
        MCI cm; void *rm = cnc_mci_new();
        struct { unsigned long id; const char *want; } cases[] = {
            {MCI_DEVTYPE_ANIMATION, "Animation"},
            {MCI_DEVTYPE_CD_AUDIO, "CD Audio"},
            {MCI_DEVTYPE_DAT, "DAT"},
            {MCI_DEVTYPE_DIGITAL_VIDEO, "Digital Video"},
            {MCI_DEVTYPE_OTHER, "Other"},
            {MCI_DEVTYPE_OVERLAY, "Overlay"},
            {MCI_DEVTYPE_SCANNER, "Scanner"},
            {MCI_DEVTYPE_SEQUENCER, "MIDI Sequencer"},
            {MCI_DEVTYPE_VCR, "VCR"},
            {MCI_DEVTYPE_VIDEODISC, "VideoDisc"},
            {MCI_DEVTYPE_WAVEFORM_AUDIO, "Wave Audio"},
            {0, NULL},
            {999, NULL},
        };
        for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
            const char *a = cm.GetDeviceTypeName(cases[i].id);
            const char *b = cnc_mci_get_device_type_name(rm, cases[i].id);
            if (!cases[i].want) {
                CHECK(a == NULL && b == NULL, "typename-null");
            } else {
                CHECK(a && b && strcmp(a, cases[i].want) == 0 && strcmp(a, b) == 0, "typename");
            }
        }
        cnc_mci_destroy(rm);
    }
    // device description: full caps, open-fail, caps-fail
    {
        reset_both();
        MCI cm; void *rm = cnc_mci_new();
        MCIDevice cd; void *rd = cnc_mci_new_device();
        memset(&cd, 0, sizeof(cd));
        CNC_MCI_Open_Set(0, 55); cnc_mci_open_set(0, 55);
        CNC_MCI_Info_Set(0, "Prod X"); cnc_mci_info_set(0, "Prod X");
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_DEVICE_TYPE, MCI_DEVTYPE_DIGITAL_VIDEO);
        cnc_mci_caps_set(0, MCI_GETDEVCAPS_DEVICE_TYPE, MCI_DEVTYPE_DIGITAL_VIDEO);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_CAN_EJECT, 0); cnc_mci_caps_set(0, MCI_GETDEVCAPS_CAN_EJECT, 0);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_CAN_PLAY, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_CAN_PLAY, 1);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_CAN_RECORD, 0); cnc_mci_caps_set(0, MCI_GETDEVCAPS_CAN_RECORD, 0);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_CAN_SAVE, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_CAN_SAVE, 1);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_COMPOUND_DEVICE, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_COMPOUND_DEVICE, 1);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_HAS_AUDIO, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_HAS_AUDIO, 1);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_HAS_VIDEO, 0); cnc_mci_caps_set(0, MCI_GETDEVCAPS_HAS_VIDEO, 0);
        CNC_MCI_Caps_Set(0, MCI_GETDEVCAPS_USES_FILES, 1); cnc_mci_caps_set(0, MCI_GETDEVCAPS_USES_FILES, 1);
        CNC_MCI_Close_Set(0); cnc_mci_close_set(0);
        CHECK(cm.GetDeviceDescription("mpegvideo", &cd) == true, "desc-cpp");
        CHECK(cnc_mci_get_device_description(rm, "mpegvideo", rd) == 1, "desc-rust");
        compare_record("desc");
        compare_device("desc", &cd, rd);
        CHECK(strcmp(cd.name, "mpegvideo") == 0, "desc-name");

        // open fails: name copied, nothing else touched
        memset(&cd, 0, sizeof(cd));
        MCIDevice cd2; memset(&cd2, 0, sizeof(cd2));
        void *rd2 = cnc_mci_new_device();
        CNC_MCI_Open_Set(3, 55); cnc_mci_open_set(3, 55);
        CHECK(cm.GetDeviceDescription("nope", &cd2) == false, "descfail-cpp");
        CHECK(cnc_mci_get_device_description(rm, "nope", rd2) == 0, "descfail-rust");
        compare_record("desc-fail");
        compare_device("desc-fail", &cd2, rd2);

        // caps fail: description still true, type/flags untouched
        memset(&cd, 0, sizeof(cd));
        void *rd3 = cnc_mci_new_device();
        CNC_MCI_Open_Set(0, 55); cnc_mci_open_set(0, 55);
        CNC_MCI_Caps_Set(6, MCI_GETDEVCAPS_CAN_PLAY, 1); cnc_mci_caps_set(6, MCI_GETDEVCAPS_CAN_PLAY, 1);
        CHECK(cm.GetDeviceDescription("mpegvideo", &cd) == true, "desccapsfail-cpp");
        CHECK(cnc_mci_get_device_description(rm, "mpegvideo", rd3) == 1, "desccapsfail-rust");
        compare_record("desc-capsfail");
        compare_device("desc-capsfail", &cd, rd3);
        cnc_mci_destroy_device(rd); cnc_mci_destroy_device(rd2); cnc_mci_destroy_device(rd3);
        cnc_mci_destroy(rm);
    }
    // enumerate devices: all, early-stop, zero count
    {
        reset_both();
        MCI cm; void *rm = cnc_mci_new();
        CNC_MCI_Sysinfo_Set(0, 2); cnc_mci_sysinfo_set(0, 2);
        CNC_MCI_DeviceName_Set(1, "dev-one"); cnc_mci_device_name_set(1, "dev-one");
        CNC_MCI_DeviceName_Set(2, "dev-two"); cnc_mci_device_name_set(2, "dev-two");
        CNC_MCI_Open_Set(0, 55); cnc_mci_open_set(0, 55);
        CNC_MCI_Info_Set(0, "Prod"); cnc_mci_info_set(0, "Prod");
        EnumCtx c1, c2;
        memset(&c1, 0, sizeof(c1)); memset(&c2, 0, sizeof(c2));
        CHECK(cm.EnumerateDevices(enum_cb, &c1) == true, "enum-cpp");
        CHECK(cnc_mci_enumerate_devices(rm, (void *)enum_cb, &c2) == 1, "enum-rust");
        CHECK(c1.count == 2 && c2.count == 2, "enum-count");
        CHECK(strcmp(c1.names[0], "dev-one") == 0 && strcmp(c2.names[0], "dev-one") == 0, "enum-n0");
        CHECK(strcmp(c1.names[1], "dev-two") == 0 && strcmp(c2.names[1], "dev-two") == 0, "enum-n1");
        compare_record("enum");

        EnumCtx c3, c4;
        memset(&c3, 0, sizeof(c3)); memset(&c4, 0, sizeof(c4));
        c3.stop_after = 1; c4.stop_after = 1;
        CHECK(cm.EnumerateDevices(enum_cb, &c3) == true, "enumstop-cpp");
        CHECK(cnc_mci_enumerate_devices(rm, (void *)enum_cb, &c4) == 1, "enumstop-rust");
        CHECK(c3.count == 1 && c4.count == 1, "enumstop-count");
        compare_record("enum-stop");

        CNC_MCI_Sysinfo_Set(0, 0); cnc_mci_sysinfo_set(0, 0);
        EnumCtx c5, c6;
        memset(&c5, 0, sizeof(c5)); memset(&c6, 0, sizeof(c6));
        CHECK(cm.EnumerateDevices(enum_cb, &c5) == true, "enum0-cpp");
        CHECK(cnc_mci_enumerate_devices(rm, (void *)enum_cb, &c6) == 1, "enum0-rust");
        CHECK(c5.count == 0 && c6.count == 0, "enum0-count");
        compare_record("enum-zero");
        cnc_mci_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
