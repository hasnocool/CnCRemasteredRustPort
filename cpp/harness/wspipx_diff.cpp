// Differential test: REDALERT/WSPIPX.CPP vs the cpp2rust translation
// (rust/cnc_wspipx), over the shared closure in
// cpp/extracted/wspipx/wspipxstub.cpp (scripted Winsock recorders,
// translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 172 own
// live lines. Swept: construction defaults, Get_Network_Card_Address
// (success + each failure), Open_Socket (init fail, success, socket
// fail), Message_Handler (wrong message, FD_READ error/success/echo,
// FD_WRITE drain). After every case the full snapshot (interface
// scalars, broadcast/node arrays, buffer counts, recorder counters)
// is compared.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS \
//     -Icpp/extracted/wspipx -isystem cpp/win32shim \
//     cpp/harness/wspipx_diff.cpp cpp/extracted/wspipx/wspipx.cpp \
//     cpp/extracted/wspipx/wspipxstub.cpp \
//     rust/target/release/libcnc_wspipx.a -lpthread -ldl -lm \
//     -o /tmp/cnc_wspipx_diff && /tmp/cnc_wspipx_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#include "wspipx.h"
#undef private

extern "C" {
void *cnc_wspipx_new(void);
void cnc_wspipx_destroy(void *ptr);
int cnc_wspipx_get_card_address(void *ptr, int card, SOCKADDR_IPX *addr);
int cnc_wspipx_open_socket(void *ptr, unsigned int socketnum);
long long cnc_wspipx_message_handler(void *ptr, unsigned int message, long long lparam);
WspipxStubRecord *cnc_wspipx_record_get(void);
void cnc_wspipx_record_reset(void);
void cnc_wspipx_socket_set(unsigned int result);
void cnc_wspipx_bind_set(int result);
void cnc_wspipx_getsockopt_set(int result, unsigned char const *netnum, unsigned char const *nodenum);
void cnc_wspipx_setsockopt_set(int result);
void cnc_wspipx_get_last_error_set(int value);
void cnc_wspipx_wsa_get_last_error_set(int value);
void cnc_wspipx_recvfrom_set(int result, unsigned char const *fill, int fill_len, unsigned char const *netnum, unsigned char const *nodenum);
void cnc_wspipx_sendto_set(int result);
void cnc_wspipx_init_set(int result);
int cnc_wspipx_snapshot(void *ptr, long long *out, int len);
WinsockBufferType *cnc_wspipx_in_packet(void *ptr, int index);
WinsockBufferType *cnc_wspipx_out_packet(void *ptr, int index);
WinsockBufferType *cnc_wspipx_new_packet(void);
void cnc_wspipx_packet_set_buffer(WinsockBufferType *packet, unsigned char const *data, int len);
void cnc_wspipx_packet_set_broadcast(WinsockBufferType *packet, int value);
void cnc_wspipx_packet_set_address(WinsockBufferType *packet, unsigned char const *netnum, unsigned char const *nodenum);
void cnc_wspipx_out_add(void *ptr, WinsockBufferType *packet);
void cnc_wspipx_set_socket(void *ptr, unsigned int value);
void cnc_wspipx_set_initialised(void *ptr, int value);
}

namespace {

int checks = 0;
int failures = 0;
char const *current_case = "";

void expect_eq(const char *label, long long got, long long want)
{
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAIL [%s] %s: got %lld want %lld\n", current_case, label, got, want);
    }
}

void expect_bytes(const char *label, void const *got, void const *want, int len)
{
    checks++;
    if (len > 0 && std::memcmp(got, want, len) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: bytes differ\n", current_case, label);
    }
}

long long hash_bytes(unsigned char const *s, int n)
{
    uint64_t h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + s[i];
    return (long long)h;
}

void snapshot_cpp(IPXInterfaceClass const &c, long long out[40])
{
    WspipxStubRecord &r = *CNC_WSPIPX_Record_Get();
    for (int i = 0; i < 40; i++) out[i] = 0;
    out[0] = c.WinsockInitialised ? 1 : 0;
    out[1] = (long long)c.Socket;
    out[2] = (long long)c.IPXSocketNumber;
    for (int i = 0; i < 4; i++) out[3 + i] = c.BroadcastNet[i];
    for (int i = 0; i < 6; i++) out[7 + i] = c.BroadcastNode[i];
    for (int i = 0; i < 6; i++) out[13 + i] = c.MyNode[i];
    out[19] = c.InBuffers.Count();
    out[20] = c.OutBuffers.Count();
    if (c.InBuffers.Count() > 0) {
        WinsockBufferType *p = c.InBuffers[0];
        out[21] = p->BufferLen;
        out[22] = p->IsBroadcast ? 1 : 0;
        int n = p->BufferLen < 0 ? 0 : (p->BufferLen > 1024 ? 1024 : p->BufferLen);
        out[23] = hash_bytes(p->Buffer, n);
        out[24] = hash_bytes(p->Address, 10);
    } else {
        out[21] = -1;
    }
    out[25] = r.SocketCalls;
    out[26] = r.SocketLastAF;
    out[27] = r.SocketLastType;
    out[28] = r.SocketLastProtocol;
    out[29] = (long long)r.SocketResult;
    out[30] = r.BindCalls;
    out[31] = r.BindResult;
    out[32] = r.GetSockOptCalls;
    out[33] = r.GetSockOptResult;
    out[34] = r.SetSockOptCalls;
    out[35] = r.CloseSocketCalls;
    out[36] = r.RecvFromCalls;
    out[37] = r.SendToCalls;
    out[38] = r.InitCalls;
    out[39] = r.ClearErrorCalls;
}

void compare_snapshot(IPXInterfaceClass const &cpp, void *rust)
{
    long long a[40], b[40];
    snapshot_cpp(cpp, a);
    int n = cnc_wspipx_snapshot(rust, b, 40);
    expect_eq("snapshot_len", n, 40);
    for (int i = 0; i < 40; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
}

void fresh(IPXInterfaceClass &cpp, void *&rust)
{
    CNC_WSPIPX_Record_Reset();
    cnc_wspipx_record_reset();
    (void)cpp;
    (void)rust;
}

unsigned char const kNet[4] = {10, 20, 30, 40};
unsigned char const kNode[6] = {1, 2, 3, 4, 5, 6};
unsigned char const kFF4[4] = {0xff, 0xff, 0xff, 0xff};
unsigned char const kFF6[6] = {0xff, 0xff, 0xff, 0xff, 0xff, 0xff};

void stage_card_ok()
{
    CNC_WSPIPX_Socket_Set(77);
    cnc_wspipx_socket_set(77);
    CNC_WSPIPX_Bind_Set(0);
    cnc_wspipx_bind_set(0);
    CNC_WSPIPX_GetSockOpt_Set(0, kNet, kNode);
    cnc_wspipx_getsockopt_set(0, kNet, kNode);
}

void stage_open_ok()
{
    CNC_WSPIPX_Init_Set(1);
    cnc_wspipx_init_set(1);
    CNC_WSPIPX_Socket_Set(55);
    cnc_wspipx_socket_set(55);
    CNC_WSPIPX_Bind_Set(0);
    cnc_wspipx_bind_set(0);
    CNC_WSPIPX_GetSockOpt_Set(0, kNet, kNode);
    cnc_wspipx_getsockopt_set(0, kNet, kNode);
    CNC_WSPIPX_SetSockOpt_Set(0);
    cnc_wspipx_setsockopt_set(0);
}

long long lparam_for(int event, int error)
{
    return ((long long)(uint32_t)event << 16) | (uint32_t)(uint16_t)error;
}

} // namespace

int main()
{
    setbuf(stdout, NULL);

    // Construction defaults.
    current_case = "ctor";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        compare_snapshot(cpp, rust);
        expect_bytes("broadcast_net_ff", cpp.BroadcastNet, kFF4, 4);
        cnc_wspipx_destroy(rust);
    }

    // Get_Network_Card_Address success.
    current_case = "card_ok";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        stage_card_ok();
        SOCKADDR_IPX ca, ra;
        std::memset(&ca, 0, sizeof(ca));
        std::memset(&ra, 0, sizeof(ra));
        int c = cpp.Get_Network_Card_Address(2, &ca) ? 1 : 0;
        int r = cnc_wspipx_get_card_address(rust, 2, &ra);
        expect_eq("ret", c, r);
        expect_eq("ret_true", c, 1);
        expect_bytes("addr_net", ca.sa_netnum, ra.sa_netnum, 4);
        expect_bytes("addr_node", ca.sa_nodenum, ra.sa_nodenum, 6);
        expect_bytes("addr_net_values", ca.sa_netnum, kNet, 4);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Get_Network_Card_Address failures.
    const char *fail_names[3] = {"card_socket_fail", "card_bind_fail", "card_opt_fail"};
    for (int stage = 0; stage < 3; stage++) {
        current_case = fail_names[stage];
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        stage_card_ok();
        if (stage == 0) {
            CNC_WSPIPX_Socket_Set((unsigned int)-1);
            cnc_wspipx_socket_set((unsigned int)-1);
        } else if (stage == 1) {
            CNC_WSPIPX_Bind_Set(-1);
            cnc_wspipx_bind_set(-1);
        } else {
            CNC_WSPIPX_GetSockOpt_Set(-1, kNet, kNode);
            cnc_wspipx_getsockopt_set(-1, kNet, kNode);
        }
        SOCKADDR_IPX ca, ra;
        std::memset(&ca, 0, sizeof(ca));
        std::memset(&ra, 0, sizeof(ra));
        int c = cpp.Get_Network_Card_Address(0, &ca) ? 1 : 0;
        int r = cnc_wspipx_get_card_address(rust, 0, &ra);
        expect_eq("ret", c, r);
        expect_eq("ret_false", c, 0);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Open_Socket: init failure.
    current_case = "open_init_fail";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        CNC_WSPIPX_Init_Set(0);
        cnc_wspipx_init_set(0);
        int c = cpp.Open_Socket(0x8813) ? 1 : 0;
        int r = cnc_wspipx_open_socket(rust, 0x8813);
        expect_eq("ret", c, r);
        expect_eq("ret_false", c, 0);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Open_Socket: success.
    current_case = "open_ok";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        stage_open_ok();
        int c = cpp.Open_Socket(0x8813) ? 1 : 0;
        int r = cnc_wspipx_open_socket(rust, 0x8813);
        expect_eq("ret", c, r);
        expect_eq("ret_true", c, 1);
        expect_eq("set_options", (*CNC_WSPIPX_Record_Get()).SetOptionsCalls,
                  (*cnc_wspipx_record_get()).SetOptionsCalls);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Open_Socket: socket creation failure.
    current_case = "open_socket_fail";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        CNC_WSPIPX_Init_Set(1);
        cnc_wspipx_init_set(1);
        CNC_WSPIPX_Socket_Set((unsigned int)-1);
        cnc_wspipx_socket_set((unsigned int)-1);
        CNC_WSPIPX_GetLastError_Set(10061);
        cnc_wspipx_get_last_error_set(10061);
        int c = cpp.Open_Socket(0x8813) ? 1 : 0;
        int r = cnc_wspipx_open_socket(rust, 0x8813);
        expect_eq("ret", c, r);
        expect_eq("ret_false", c, 0);
        expect_eq("debug_calls", (*CNC_WSPIPX_Record_Get()).DebugStringCalls,
                  (*cnc_wspipx_record_get()).DebugStringCalls);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: wrong message.
    current_case = "msg_wrong";
    {
        IPXInterfaceClass cpp;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        long long c = cpp.Message_Handler(0, 0x9999, 0, lparam_for(FD_READ, 0));
        long long r = cnc_wspipx_message_handler(rust, 0x9999, lparam_for(FD_READ, 0));
        expect_eq("ret", c, r);
        expect_eq("ret_one", c, 1);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: FD_READ with select error.
    current_case = "msg_read_error";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        cnc_wspipx_set_socket(rust, 55);
        cpp.Socket = 55;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        long long c = cpp.Message_Handler(0, WM_IPXASYNCEVENT, 0, lparam_for(FD_READ, 10035));
        long long r = cnc_wspipx_message_handler(rust, WM_IPXASYNCEVENT, lparam_for(FD_READ, 10035));
        expect_eq("ret", c, r);
        expect_eq("ret_zero", c, 0);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: FD_READ success queues a packet.
    current_case = "msg_read_ok";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        cnc_wspipx_set_socket(rust, 55);
        cpp.Socket = 55;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        unsigned char const fill[5] = {'H', 'E', 'L', 'L', 'O'};
        CNC_WSPIPX_RecvFrom_Set(5, fill, 5, kNet, kNode);
        cnc_wspipx_recvfrom_set(5, fill, 5, kNet, kNode);
        long long c = cpp.Message_Handler(0, WM_IPXASYNCEVENT, 0, lparam_for(FD_READ, 0));
        long long r = cnc_wspipx_message_handler(rust, WM_IPXASYNCEVENT, lparam_for(FD_READ, 0));
        expect_eq("ret", c, r);
        expect_eq("in_count", cpp.InBuffers.Count(), 1);
        compare_snapshot(cpp, rust);
        WinsockBufferType *rp = cnc_wspipx_in_packet(rust, 0);
        expect_eq("rust_in_present", rp != 0 ? 1 : 0, 1);
        if (rp && cpp.InBuffers.Count() > 0) {
            expect_bytes("packet_buffer", cpp.InBuffers[0]->Buffer, rp->Buffer, 5);
            expect_bytes("packet_addr_net", cpp.InBuffers[0]->Address, rp->Address, 4);
        }
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: FD_READ own-broadcast echo suppressed.
    current_case = "msg_read_echo";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        cnc_wspipx_set_socket(rust, 55);
        cpp.Socket = 55;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        unsigned char const fill[3] = {'X', 'Y', 'Z'};
        CNC_WSPIPX_RecvFrom_Set(3, fill, 3, kFF4, kFF6);
        cnc_wspipx_recvfrom_set(3, fill, 3, kFF4, kFF6);
        long long c = cpp.Message_Handler(0, WM_IPXASYNCEVENT, 0, lparam_for(FD_READ, 0));
        long long r = cnc_wspipx_message_handler(rust, WM_IPXASYNCEVENT, lparam_for(FD_READ, 0));
        expect_eq("ret", c, r);
        expect_eq("in_count_zero", cpp.InBuffers.Count(), 0);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: FD_WRITE drains broadcast + unicast packets.
    current_case = "msg_write_ok";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        cnc_wspipx_set_socket(rust, 55);
        cpp.Socket = 55;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        WinsockBufferType *p1 = new WinsockBufferType();
        std::memset(p1, 0, sizeof(*p1));
        std::memcpy(p1->Buffer, "PING", 4);
        p1->BufferLen = 4;
        p1->IsBroadcast = true;
        cpp.OutBuffers.Add(p1);
        WinsockBufferType *p2 = new WinsockBufferType();
        std::memset(p2, 0, sizeof(*p2));
        std::memcpy(p2->Buffer, "PONG", 4);
        p2->BufferLen = 4;
        p2->IsBroadcast = false;
        IPXAddressClass *pa = (IPXAddressClass *)(p2->Address);
        pa->Set_Address((unsigned char *)kNet, (unsigned char *)kNode);
        cpp.OutBuffers.Add(p2);
        WinsockBufferType *rp1 = cnc_wspipx_new_packet();
        cnc_wspipx_packet_set_buffer(rp1, (unsigned char const *)"PING", 4);
        cnc_wspipx_packet_set_broadcast(rp1, 1);
        cnc_wspipx_out_add(rust, rp1);
        WinsockBufferType *rp2 = cnc_wspipx_new_packet();
        cnc_wspipx_packet_set_buffer(rp2, (unsigned char const *)"PONG", 4);
        cnc_wspipx_packet_set_broadcast(rp2, 0);
        cnc_wspipx_packet_set_address(rp2, kNet, kNode);
        cnc_wspipx_out_add(rust, rp2);
        CNC_WSPIPX_SendTo_Set(4);
        cnc_wspipx_sendto_set(4);
        long long c = cpp.Message_Handler(0, WM_IPXASYNCEVENT, 0, lparam_for(FD_WRITE, 0));
        long long r = cnc_wspipx_message_handler(rust, WM_IPXASYNCEVENT, lparam_for(FD_WRITE, 0));
        expect_eq("ret", c, r);
        expect_eq("out_drained", cpp.OutBuffers.Count(), 0);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    // Message_Handler: FD_WRITE send error breaks with packet kept.
    current_case = "msg_write_error";
    {
        IPXInterfaceClass cpp;
        void *rust = cnc_wspipx_new();
        fresh(cpp, rust);
        cnc_wspipx_set_socket(rust, 55);
        cpp.Socket = 55;
        cpp.IPXSocketNumber = 0; // shipped ctor leaves it uninitialized
        WinsockBufferType *p1 = new WinsockBufferType();
        std::memset(p1, 0, sizeof(*p1));
        std::memcpy(p1->Buffer, "PING", 4);
        p1->BufferLen = 4;
        p1->IsBroadcast = true;
        cpp.OutBuffers.Add(p1);
        WinsockBufferType *rp1 = cnc_wspipx_new_packet();
        cnc_wspipx_packet_set_buffer(rp1, (unsigned char const *)"PING", 4);
        cnc_wspipx_packet_set_broadcast(rp1, 1);
        cnc_wspipx_out_add(rust, rp1);
        CNC_WSPIPX_SendTo_Set(-1);
        cnc_wspipx_sendto_set(-1);
        CNC_WSPIPX_WSAGetLastError_Set(10051);
        cnc_wspipx_wsa_get_last_error_set(10051);
        long long c = cpp.Message_Handler(0, WM_IPXASYNCEVENT, 0, lparam_for(FD_WRITE, 0));
        long long r = cnc_wspipx_message_handler(rust, WM_IPXASYNCEVENT, lparam_for(FD_WRITE, 0));
        expect_eq("ret", c, r);
        expect_eq("out_kept", cpp.OutBuffers.Count(), 1);
        compare_snapshot(cpp, rust);
        cnc_wspipx_destroy(rust);
    }

    std::printf("wspipx_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
