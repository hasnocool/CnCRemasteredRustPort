// Differential test: TcpipManagerClass from TIBERIANDAWN/TCPIP.CPP vs the
// cpp2rust translation.
//
// The C++ side is the extraction (`cpp/extracted/tcpip_td`: the shipped
// tcpip.cpp over tcpipstub.h, the Winsock/Win32 recorders), the same
// code cpp2rust consumed. Both sides run over zeroed storage with the
// shipped constructor, the recorder is reset per case, and the numeric
// snapshot (shipped field order, TCPIP.H:142-172), the recorder, the
// string fields and the ring buffers are compared.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS \
//     -Icpp/extracted/tcpip_td cpp/harness/tcpip_td_diff.cpp \
//     cpp/extracted/tcpip_td/tcpip.cpp cpp/extracted/tcpip_td/tcpipstub.cpp \
//     rust/target/release/libcnc_tcpip_td.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define private public
#include "tcpip.h"
#undef private

extern "C" {
typedef struct TcpipManagerClass TcpipManagerClassRust;
void *cnc_tcpip_td_create(void);
void cnc_tcpip_td_destroy(void *value);
void *cnc_tcpip_td_global_init(void);
void *cnc_tcpip_td_global(void);
int cnc_tcpip_td_init_method(void *value);
void cnc_tcpip_td_close_method(void *value);
void cnc_tcpip_td_start_server(void *value);
void cnc_tcpip_td_start_client(void *value);
int cnc_tcpip_td_read_method(void *value, void *buffer, int len);
void cnc_tcpip_td_write_method(void *value, void *buffer, int len);
int cnc_tcpip_td_add_client(void *value);
void cnc_tcpip_td_message_handler(void *value, unsigned int message, int lparam);
void cnc_tcpip_td_copy_to_in_buffer(void *value, int bytes);
void cnc_tcpip_td_set_host_address(void *value, char *address);
void cnc_tcpip_td_close_socket(void *value, unsigned int sock);
void cnc_tcpip_td_set_protocol_udp(void *value, int state);
void cnc_tcpip_td_clear_socket_error(void *value, unsigned int sock);
int cnc_tcpip_td_get_connected(void *value);
unsigned int cnc_tcpip_td_get_connection_status(void *value);
CNC_TCPIP_Record *cnc_tcpip_td_record_get(void);
void cnc_tcpip_td_record_reset(void);
void cnc_tcpip_td_wsa_startup_set(int result, unsigned short version);
void cnc_tcpip_td_socket_result_set(unsigned int result);
void cnc_tcpip_td_bind_result_set(int result);
void cnc_tcpip_td_setsockopt_result_set(int result);
void cnc_tcpip_td_getsockopt_value_set(unsigned int value);
void cnc_tcpip_td_accept_result_set(unsigned int result, unsigned int addr);
void cnc_tcpip_td_async_select_result_set(int result);
void cnc_tcpip_td_async_result_set(void *result);
void cnc_tcpip_td_recvfrom_set(int result, unsigned int addr, unsigned char const *fill, int fill_len);
void cnc_tcpip_td_sendto_result_set(int result);
void cnc_tcpip_td_last_error_set(int result);
void cnc_tcpip_td_inet_addr_result_set(unsigned int result);
void cnc_tcpip_td_keyboard_result_set(int result);
void cnc_tcpip_td_send_message_result_set(int result);
void cnc_tcpip_td_main_window_set(void *value);
void *cnc_tcpip_td_main_window_get(void);
int cnc_tcpip_td_server_get(void);
void cnc_tcpip_td_server_set(int value);
char const *cnc_tcpip_td_planet_ip_get(void);
void cnc_tcpip_td_planet_ip_set(char const *value);
long long cnc_tcpip_td_planet_port_get(void);
void cnc_tcpip_td_planet_port_set(long long value);
int cnc_tcpip_td_planet_is_host_get(void);
void cnc_tcpip_td_planet_is_host_set(int value);
int cnc_tcpip_td_snapshot(TcpipManagerClassRust const *value, long long *out, int len);
void cnc_tcpip_td_set_sockets(void *value, unsigned int listen_sock, unsigned int connect_sock, unsigned int udp_sock);
void cnc_tcpip_td_set_flags(void *value, int initialised, int is_server, int connected, int use_udp, unsigned int status);
void cnc_tcpip_td_set_async(void *value, void *async_value);
void cnc_tcpip_td_set_heads(void *value, int tx_head, int tx_tail, int rx_head, int rx_tail);
void cnc_tcpip_td_set_buffer_sizes(void *value, int receive, int send);
void cnc_tcpip_td_set_addresses(void *value, unsigned int client_ip, unsigned int udp_ip, unsigned int server_addr);
void cnc_tcpip_td_set_rx_slot(void *value, int index, char const *data, int len, int data_length, int in_use);
void cnc_tcpip_td_set_tx_slot(void *value, int index, char const *data, int len, int data_length, int in_use);
void cnc_tcpip_td_set_receive_buffer(void *value, char const *data, int len);
void cnc_tcpip_td_set_hostbuff_hostent(void *value, char const *name, unsigned char const *addr);
void cnc_tcpip_td_set_server_strings(void *value, char const *name, char const *dot_addr);
char const *cnc_tcpip_td_client_name_get(void *value);
char const *cnc_tcpip_td_server_name_get(void *value);
char const *cnc_tcpip_td_server_dot_addr_get(void *value);
char const *cnc_tcpip_td_host_address_get(void *value);
char const *cnc_tcpip_td_receive_buffer_get(void *value);
char const *cnc_tcpip_td_tx_buffer_get(void *value, int index);
char const *cnc_tcpip_td_rx_buffer_get(void *value, int index);
}

namespace {

int checks;
int failures;
char const *current_case;

void expect_eq(const char *label, long long got, long long want) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAIL [%s] %s: got %lld want %lld\n", current_case, label, got, want);
    }
}

void expect_str(const char *label, char const *got, char const *want) {
    checks++;
    if (std::strcmp(got, want) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: got \"%s\" want \"%s\"\n", current_case, label, got, want);
    }
}

void expect_bytes(const char *label, void const *got, void const *want, int len) {
    checks++;
    if (len > 0 && std::memcmp(got, want, len) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: bytes differ\n", current_case, label);
    }
}

alignas(TcpipManagerClass) unsigned char cpp_storage[sizeof(TcpipManagerClass)];
TcpipManagerClass *cpp_obj;
void *rust_obj;

void destroy_current() {
    if (cpp_obj) {
        cpp_obj->~TcpipManagerClass();
        cpp_obj = nullptr;
    }
    if (rust_obj) {
        cnc_tcpip_td_destroy(rust_obj);
        rust_obj = nullptr;
    }
}

void fresh() {
    destroy_current();
    std::memset(cpp_storage, 0, sizeof(cpp_storage));
    cpp_obj = new (cpp_storage) TcpipManagerClass();
    rust_obj = cnc_tcpip_td_create();
    CNC_TCPIP_Record_Reset();
    cnc_tcpip_td_record_reset();
    CNC_TCPIP_MainWindow_Set((void*)0xABCD);
    cnc_tcpip_td_main_window_set((void*)0xABCD);
    std::strcpy(PlanetWestwoodIPAddress, "206.154.108.87");
    cnc_tcpip_td_planet_ip_set("206.154.108.87");
    PlanetWestwoodPortNumber = 1234;
    cnc_tcpip_td_planet_port_set(1234);
    PlanetWestwoodIsHost = false;
    cnc_tcpip_td_planet_is_host_set(0);
    Server = false;
    cnc_tcpip_td_server_set(0);
}

void snapshot_cpp(long long out[84]) {
    TcpipManagerClass &v = *cpp_obj;
    for (int i = 0; i < 84; i++) out[i] = 0;
    out[0] = v.WinsockInitialised;
    out[1] = v.WinsockInfo.wVersion;
    out[2] = v.WinsockInfo.wHighVersion;
    out[3] = (long long)v.ListenSocket;
    out[4] = (long long)v.ConnectSocket;
    out[5] = (long long)v.UDPSocket;
    out[6] = (long long)v.ClientIPAddress.s_addr;
    out[7] = (long long)(intptr_t)v.Async;
    out[8] = v.IsServer;
    out[9] = v.Connected;
    out[10] = (long long)v.Server.Addr.s_addr;
    out[11] = (long long)v.ConnectStatus;
    out[12] = v.UseUDP;
    out[13] = (long long)v.UDPIPAddress.s_addr;
    out[14] = v.SocketReceiveBuffer;
    out[15] = v.SocketSendBuffer;
    out[16] = v.TXBufferHead;
    out[17] = v.TXBufferTail;
    out[18] = v.RXBufferHead;
    out[19] = v.RXBufferTail;
    for (int i = 0; i < 16; i++) {
        out[20 + i] = v.TransmitBuffers[i].InUse ? 1 : 0;
        out[36 + i] = v.TransmitBuffers[i].DataLength;
        out[52 + i] = v.ReceiveBuffers[i].InUse ? 1 : 0;
        out[68 + i] = v.ReceiveBuffers[i].DataLength;
    }
}

void compare_snapshot() {
    long long a[84];
    long long b[84];
    snapshot_cpp(a);
    int n = cnc_tcpip_td_snapshot((TcpipManagerClassRust const*)rust_obj, b, 84);
    expect_eq("snapshot_len", n, 84);
    for (int i = 0; i < 84; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
}

void compare_record(bool compare_setsockopt_value = true) {
    CNC_TCPIP_Record &a = *CNC_TCPIP_Record_Get();
    CNC_TCPIP_Record &b = *cnc_tcpip_td_record_get();
#define CMP(field) expect_eq("record." #field, (long long)a.field, (long long)b.field)
    CMP(WsaStartupCalls); CMP(WsaStartupResult); CMP(WsaVersion); CMP(WsacleanupCalls);
    CMP(CancelCalls);
    expect_eq("record.CancelLast", (long long)(intptr_t)a.CancelLast, (long long)(intptr_t)b.CancelLast);
    CMP(SocketCalls); CMP(SocketFamily); CMP(SocketType); CMP(SocketProtocol); CMP(SocketResult);
    CMP(BindCalls); CMP(BindResult); CMP(BindPort); CMP(BindAddr);
    CMP(SetsockoptCalls); CMP(SetsockoptResult); CMP(SetsockoptLevel); CMP(SetsockoptOptname);
    if (compare_setsockopt_value) CMP(SetsockoptValue);
    CMP(GetsockoptCalls); CMP(GetsockoptResult); CMP(GetsockoptValue);
    CMP(AcceptCalls); CMP(AcceptResult); CMP(AcceptAddr);
    CMP(CloseSocketCalls);
    for (int i = 0; i < 8; i++) CMP(CloseSocketLast[i]);
    CMP(AsyncSelectCalls); CMP(AsyncSelectResult); CMP(AsyncSelectSocket); CMP(AsyncSelectMsg); CMP(AsyncSelectEvent);
    CMP(AsyncGetByAddrCalls); CMP(AsyncGetByNameCalls);
    expect_eq("record.AsyncResult", (long long)(intptr_t)a.AsyncResult, (long long)(intptr_t)b.AsyncResult);
    CMP(AsyncLastLen); CMP(AsyncLastType);
    CMP(RecvfromCalls); CMP(RecvfromResult); CMP(RecvfromAddr); CMP(RecvFillLen);
    expect_bytes("record.RecvFill", a.RecvFill, b.RecvFill, 32);
    CMP(SendtoCalls); CMP(SendtoResult); CMP(SendtoLen);
    expect_bytes("record.SendtoData", a.SendtoData, b.SendtoData, 32);
    CMP(SendtoPort); CMP(SendtoAddr);
    CMP(LastErrorCalls); CMP(LastErrorResult);
    CMP(InetAddrCalls); CMP(InetAddrResult);
    CMP(KeyboardChecks); CMP(KeyboardResult);
    CMP(SendMessageCalls); CMP(SendMessageMsg); CMP(SendMessageLParam); CMP(SendMessageResult);
#undef CMP
}

void compare_strings() {
    expect_str("ClientName", cpp_obj->ClientName, cnc_tcpip_td_client_name_get(rust_obj));
    expect_str("Server.Name", cpp_obj->Server.Name, cnc_tcpip_td_server_name_get(rust_obj));
    expect_str("Server.DotAddr", cpp_obj->Server.DotAddr, cnc_tcpip_td_server_dot_addr_get(rust_obj));
    expect_str("HostAddress", cpp_obj->HostAddress, cnc_tcpip_td_host_address_get(rust_obj));
}

void compare_all(bool compare_setsockopt_value = true) {
    compare_snapshot();
    compare_record(compare_setsockopt_value);
    compare_strings();
}

void set_hostbuff(char const *name, unsigned char const addr[4]) {
    static char name_buf[64];
    static unsigned char addr_buf[4];
    std::strcpy(name_buf, name);
    std::memcpy(addr_buf, addr, 4);
    hostent h;
    std::memset(&h, 0, sizeof(h));
    h.h_name = name_buf;
    h.h_addr = (char*)addr_buf;
    h.h_addrtype = AF_INET;
    h.h_length = 4;
    std::memcpy(&cpp_obj->HostBuff[0], &h, sizeof(h));
    cnc_tcpip_td_set_hostbuff_hostent(rust_obj, name, addr);
}

long long lp(int event, int error) {
    return (long long)((unsigned int)event | ((unsigned int)error << 16));
}

void begin(const char *name) {
    current_case = name;
    fresh();
    std::printf("case %s\n", name);
}

void case_ctor() {
    begin("ctor");
    compare_all();
    expect_eq("Get_Connected", cpp_obj->Get_Connected(), cnc_tcpip_td_get_connected(rust_obj));
    expect_eq("Get_Connection_Status", cpp_obj->Get_Connection_Status(), (int)cnc_tcpip_td_get_connection_status(rust_obj));
}

void case_init_ok() {
    begin("init_ok");
    CNC_TCPIP_WsaStartup_Set(0, 0x0101);
    cnc_tcpip_td_wsa_startup_set(0, 0x0101);
    int a = cpp_obj->Init();
    int b = cnc_tcpip_td_init_method(rust_obj);
    expect_eq("ret", a, b);
    expect_eq("ret_value", a, 1);
    int a2 = cpp_obj->Init();
    int b2 = cnc_tcpip_td_init_method(rust_obj);
    expect_eq("ret2", a2, b2);
    compare_all();
}

void case_init_fail() {
    begin("init_startup_fail");
    CNC_TCPIP_WsaStartup_Set(-1, 0x0101);
    cnc_tcpip_td_wsa_startup_set(-1, 0x0101);
    expect_eq("ret", cpp_obj->Init(), cnc_tcpip_td_init_method(rust_obj));
    compare_all();
    begin("init_version_mismatch");
    CNC_TCPIP_WsaStartup_Set(0, 0x0102);
    cnc_tcpip_td_wsa_startup_set(0, 0x0102);
    expect_eq("ret", cpp_obj->Init(), cnc_tcpip_td_init_method(rust_obj));
    compare_all();
}

void case_close() {
    begin("close_uninitialised");
    cpp_obj->Close();
    cnc_tcpip_td_close_method(rust_obj);
    compare_all();
    begin("close_all");
    cpp_obj->WinsockInitialised = TRUE;
    cpp_obj->ListenSocket = 11;
    cpp_obj->ConnectSocket = 22;
    cpp_obj->UDPSocket = 33;
    cpp_obj->Async = (HANDLE)0x1234;
    cpp_obj->Connected = TRUE;
    cnc_tcpip_td_set_flags(rust_obj, 1, 0, 1, 1, 0);
    cnc_tcpip_td_set_sockets(rust_obj, 11, 22, 33);
    cnc_tcpip_td_set_async(rust_obj, (void*)0x1234);
    cpp_obj->Close();
    cnc_tcpip_td_close_method(rust_obj);
    compare_all();
    CNC_TCPIP_Record &r = *CNC_TCPIP_Record_Get();
    expect_eq("close_last0", r.CloseSocketLast[0], 22);
    expect_eq("close_last1", r.CloseSocketLast[1], 11);
    expect_eq("close_last2_udp_bug", r.CloseSocketLast[2], 4294967295LL);
}

void case_start_client_numeric() {
    begin("start_client_numeric");
    CNC_TCPIP_InetAddr_Result_Set(0x01020304u);
    cnc_tcpip_td_inet_addr_result_set(0x01020304u);
    CNC_TCPIP_Socket_Result_Set(7);
    cnc_tcpip_td_socket_result_set(7);
    cpp_obj->Start_Client();
    cnc_tcpip_td_start_client(rust_obj);
    compare_all();
}

void case_start_client_resolving() {
    begin("start_client_resolving");
    CNC_TCPIP_InetAddr_Result_Set(0xffffffffu);
    cnc_tcpip_td_inet_addr_result_set(0xffffffffu);
    CNC_TCPIP_Socket_Result_Set(7);
    cnc_tcpip_td_socket_result_set(7);
    CNC_TCPIP_Async_Result_Set((void*)0x1234);
    cnc_tcpip_td_async_result_set((void*)0x1234);
    cpp_obj->Start_Client();
    cnc_tcpip_td_start_client(rust_obj);
    compare_all();
}

void case_start_client_failures() {
    begin("start_client_socket_fail");
    CNC_TCPIP_Socket_Result_Set(0xffffffffu);
    cnc_tcpip_td_socket_result_set(0xffffffffu);
    cpp_obj->Start_Client();
    cnc_tcpip_td_start_client(rust_obj);
    compare_all();
    begin("start_client_bind_fail");
    CNC_TCPIP_Socket_Result_Set(7);
    cnc_tcpip_td_socket_result_set(7);
    CNC_TCPIP_Bind_Result_Set(-1);
    cnc_tcpip_td_bind_result_set(-1);
    cpp_obj->Start_Client();
    cnc_tcpip_td_start_client(rust_obj);
    compare_all();
}

void case_start_server() {
    begin("start_server");
    CNC_TCPIP_InetAddr_Result_Set(0x01020304u);
    cnc_tcpip_td_inet_addr_result_set(0x01020304u);
    CNC_TCPIP_Socket_Result_Set(7);
    cnc_tcpip_td_socket_result_set(7);
    cpp_obj->Start_Server();
    cnc_tcpip_td_start_server(rust_obj);
    compare_all();
}

void case_write() {
    begin("write_udp");
    char data[] = "HELLO";
    cpp_obj->Write(data, 5);
    cnc_tcpip_td_write_method(rust_obj, data, 5);
    compare_all();
    expect_bytes("tx0", cpp_obj->TransmitBuffers[0].Buffer, cnc_tcpip_td_tx_buffer_get(rust_obj, 0), 5);
    begin("write_tcp");
    cpp_obj->Set_Protocol_UDP(FALSE);
    cnc_tcpip_td_set_protocol_udp(rust_obj, 0);
    cpp_obj->Write(data, 5);
    cnc_tcpip_td_write_method(rust_obj, data, 5);
    compare_all();
    begin("write_slot_busy");
    std::memcpy(cpp_obj->TransmitBuffers[0].Buffer, "OLDOLD", 6);
    cpp_obj->TransmitBuffers[0].DataLength = 9;
    cpp_obj->TransmitBuffers[0].InUse = true;
    cnc_tcpip_td_set_tx_slot(rust_obj, 0, "OLDOLD", 6, 9, 1);
    cpp_obj->Write(data, 5);
    cnc_tcpip_td_write_method(rust_obj, data, 5);
    compare_all();
    expect_bytes("tx_busy", cpp_obj->TransmitBuffers[0].Buffer, cnc_tcpip_td_tx_buffer_get(rust_obj, 0), 6);
}

void case_read() {
    begin("read_empty");
    char buf_a[16] = {0};
    char buf_b[16] = {0};
    expect_eq("ret", cpp_obj->Read(buf_a, 10), cnc_tcpip_td_read_method(rust_obj, buf_b, 10));
    compare_all();
    begin("read_slot_truncated");
    std::memcpy(cpp_obj->ReceiveBuffers[0].Buffer, "WORLD", 5);
    cpp_obj->ReceiveBuffers[0].DataLength = 5;
    cpp_obj->ReceiveBuffers[0].InUse = true;
    cnc_tcpip_td_set_rx_slot(rust_obj, 0, "WORLD", 5, 5, 1);
    expect_eq("ret", cpp_obj->Read(buf_a, 3), cnc_tcpip_td_read_method(rust_obj, buf_b, 3));
    expect_bytes("buf", buf_a, buf_b, 3);
    compare_all();
    begin("read_slot_exact_double_eval");
    std::memcpy(cpp_obj->ReceiveBuffers[0].Buffer, "WORLD", 5);
    cpp_obj->ReceiveBuffers[0].DataLength = 3;
    cpp_obj->ReceiveBuffers[0].InUse = true;
    cnc_tcpip_td_set_rx_slot(rust_obj, 0, "WORLD", 5, 3, 1);
    expect_eq("ret", cpp_obj->Read(buf_a, 10), cnc_tcpip_td_read_method(rust_obj, buf_b, 10));
    expect_bytes("buf", buf_a, buf_b, 5);
    compare_all();
}

void case_copy_and_misc() {
    begin("copy_to_in_buffer");
    std::memcpy(cpp_obj->ReceiveBuffer, "ABCDE", 5);
    cnc_tcpip_td_set_receive_buffer(rust_obj, "ABCDE", 5);
    cpp_obj->Copy_To_In_Buffer(3);
    cnc_tcpip_td_copy_to_in_buffer(rust_obj, 3);
    compare_all();
    expect_bytes("rx0", cpp_obj->ReceiveBuffers[0].Buffer, cnc_tcpip_td_rx_buffer_get(rust_obj, 0), 3);
    begin("copy_to_in_buffer_busy");
    cpp_obj->ReceiveBuffers[0].InUse = true;
    cpp_obj->ReceiveBuffers[0].DataLength = 7;
    cnc_tcpip_td_set_rx_slot(rust_obj, 0, "", 0, 7, 1);
    std::memcpy(cpp_obj->ReceiveBuffer, "ABCDE", 5);
    cnc_tcpip_td_set_receive_buffer(rust_obj, "ABCDE", 5);
    cpp_obj->Copy_To_In_Buffer(2);
    cnc_tcpip_td_copy_to_in_buffer(rust_obj, 2);
    compare_all();
    begin("set_host_address_and_udp");
    cpp_obj->Set_Host_Address((char*)"10.0.0.9");
    cnc_tcpip_td_set_host_address(rust_obj, (char*)"10.0.0.9");
    cpp_obj->Set_Protocol_UDP(FALSE);
    cnc_tcpip_td_set_protocol_udp(rust_obj, 0);
    compare_all();
}

void case_close_socket_and_clear_error() {
    begin("close_socket_direct");
    cpp_obj->Close_Socket(42);
    cnc_tcpip_td_close_socket(rust_obj, 42);
    compare_all();
    begin("clear_socket_error");
    CNC_TCPIP_Getsockopt_Value_Set(77);
    cnc_tcpip_td_getsockopt_value_set(77);
    cpp_obj->Clear_Socket_Error(9);
    cnc_tcpip_td_clear_socket_error(rust_obj, 9);
    compare_all();
}

void setup_accept_ok() {
    CNC_TCPIP_Accept_Result_Set(9, 0x0A0B0C0Du);
    cnc_tcpip_td_accept_result_set(9, 0x0A0B0C0Du);
    CNC_TCPIP_Socket_Result_Set(7);
    cnc_tcpip_td_socket_result_set(7);
    CNC_TCPIP_Async_Result_Set((void*)0x1234);
    cnc_tcpip_td_async_result_set((void*)0x1234);
    cpp_obj->ListenSocket = 11;
    cnc_tcpip_td_set_sockets(rust_obj, 11, 0, 0);
}

void case_add_client() {
    begin("add_client_ok");
    setup_accept_ok();
    expect_eq("ret", cpp_obj->Add_Client(), cnc_tcpip_td_add_client(rust_obj));
    compare_all(false);
    begin("add_client_accept_fail");
    CNC_TCPIP_Accept_Result_Set(0xffffffffu, 0x0A0B0C0Du);
    cnc_tcpip_td_accept_result_set(0xffffffffu, 0x0A0B0C0Du);
    cpp_obj->ListenSocket = 11;
    cnc_tcpip_td_set_sockets(rust_obj, 11, 0, 0);
    expect_eq("ret", cpp_obj->Add_Client(), cnc_tcpip_td_add_client(rust_obj));
    compare_all();
    begin("add_client_udp_socket_fail");
    CNC_TCPIP_Accept_Result_Set(9, 0x0A0B0C0Du);
    cnc_tcpip_td_accept_result_set(9, 0x0A0B0C0Du);
    CNC_TCPIP_Socket_Result_Set(0xffffffffu);
    cnc_tcpip_td_socket_result_set(0xffffffffu);
    CNC_TCPIP_Async_Result_Set((void*)0x1234);
    cnc_tcpip_td_async_result_set((void*)0x1234);
    cpp_obj->ListenSocket = 11;
    cnc_tcpip_td_set_sockets(rust_obj, 11, 0, 0);
    expect_eq("ret", cpp_obj->Add_Client(), cnc_tcpip_td_add_client(rust_obj));
    compare_all(false);
    begin("add_client_bind_fail");
    setup_accept_ok();
    CNC_TCPIP_Bind_Result_Set(-1);
    cnc_tcpip_td_bind_result_set(-1);
    expect_eq("ret", cpp_obj->Add_Client(), cnc_tcpip_td_add_client(rust_obj));
    compare_all(false);
}

void case_message_host() {
    unsigned char addr1[4] = {1, 2, 3, 4};
    begin("msg_hostbyaddr_server");
    cpp_obj->IsServer = TRUE;
    cpp_obj->Async = (HANDLE)0x1234;
    cnc_tcpip_td_set_flags(rust_obj, 0, 1, 0, 1, 0);
    cnc_tcpip_td_set_async(rust_obj, (void*)0x1234);
    set_hostbuff("clienthost", addr1);
    cpp_obj->Message_Handler(nullptr, WM_HOSTBYADDRESS, 0, 0);
    cnc_tcpip_td_message_handler(rust_obj, WM_HOSTBYADDRESS, 0);
    compare_all();
    begin("msg_hostbyaddr_client_error");
    cpp_obj->Async = (HANDLE)0x1234;
    std::strcpy(cpp_obj->Server.Name, "OLDNAME");
    cnc_tcpip_td_set_async(rust_obj, (void*)0x1234);
    cnc_tcpip_td_set_server_strings(rust_obj, "OLDNAME", "");
    cpp_obj->Message_Handler(nullptr, WM_HOSTBYADDRESS, 0, 5);
    cnc_tcpip_td_message_handler(rust_obj, WM_HOSTBYADDRESS, 5);
    compare_all();
    unsigned char addr9[4] = {9, 9, 9, 9};
    begin("msg_hostbyname_ok");
    set_hostbuff("somehost", addr9);
    cpp_obj->Message_Handler(nullptr, WM_HOSTBYNAME, 0, 0);
    cnc_tcpip_td_message_handler(rust_obj, WM_HOSTBYNAME, 0);
    compare_all();
    begin("msg_hostbyname_fail");
    std::strcpy(cpp_obj->Server.Name, "OLDNAME");
    cnc_tcpip_td_set_server_strings(rust_obj, "OLDNAME", "1.1.1.1");
    cpp_obj->Message_Handler(nullptr, WM_HOSTBYNAME, 0, 7);
    cnc_tcpip_td_message_handler(rust_obj, WM_HOSTBYNAME, 7);
    compare_all();
}

void case_message_accept() {
    begin("msg_accept_ok");
    setup_accept_ok();
    cpp_obj->Message_Handler(nullptr, WM_ACCEPT, 0, 0);
    cnc_tcpip_td_message_handler(rust_obj, WM_ACCEPT, 0);
    compare_all(false);
    begin("msg_accept_error");
    setup_accept_ok();
    cpp_obj->Message_Handler(nullptr, WM_ACCEPT, 0, (LONG)lp(0, 3));
    cnc_tcpip_td_message_handler(rust_obj, WM_ACCEPT, (int)lp(0, 3));
    compare_all();
    begin("msg_accept_add_client_fail");
    CNC_TCPIP_Accept_Result_Set(0xffffffffu, 0);
    cnc_tcpip_td_accept_result_set(0xffffffffu, 0);
    cpp_obj->ListenSocket = 11;
    cnc_tcpip_td_set_sockets(rust_obj, 11, 0, 0);
    cpp_obj->Message_Handler(nullptr, WM_ACCEPT, 0, 0);
    cnc_tcpip_td_message_handler(rust_obj, WM_ACCEPT, 0);
    compare_all();
}

void case_message_udp() {
    begin("msg_udp_read");
    cpp_obj->UDPSocket = 7;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 0, 7);
    unsigned char fill[] = {'P', 'I', 'N', 'G', '!'};
    CNC_TCPIP_Recvfrom_Set(5, 0x05060708u, fill, 5);
    cnc_tcpip_td_recvfrom_set(5, 0x05060708u, fill, 5);
    cpp_obj->Message_Handler(nullptr, WM_UDPASYNCEVENT, 0, (LONG)lp(FD_READ, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_UDPASYNCEVENT, (int)lp(FD_READ, 0));
    compare_all();
    expect_bytes("rx0", cpp_obj->ReceiveBuffers[0].Buffer, cnc_tcpip_td_rx_buffer_get(rust_obj, 0), 5);
    begin("msg_udp_read_error");
    cpp_obj->UDPSocket = 7;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 0, 7);
    cpp_obj->Message_Handler(nullptr, WM_UDPASYNCEVENT, 0, (LONG)lp(FD_READ, 9));
    cnc_tcpip_td_message_handler(rust_obj, WM_UDPASYNCEVENT, (int)lp(FD_READ, 9));
    compare_all();
    begin("msg_udp_write");
    cpp_obj->UDPSocket = 7;
    cpp_obj->UDPIPAddress.s_addr = 0x0A0B0C0Du;
    std::memcpy(cpp_obj->TransmitBuffers[0].Buffer, "DATA", 4);
    cpp_obj->TransmitBuffers[0].DataLength = 4;
    cpp_obj->TransmitBuffers[0].InUse = true;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 0, 7);
    cnc_tcpip_td_set_addresses(rust_obj, 0, 0x0A0B0C0Du, 0);
    cnc_tcpip_td_set_tx_slot(rust_obj, 0, "DATA", 4, 4, 1);
    CNC_TCPIP_Sendto_Result_Set(4);
    cnc_tcpip_td_sendto_result_set(4);
    cpp_obj->Message_Handler(nullptr, WM_UDPASYNCEVENT, 0, (LONG)lp(FD_WRITE, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_UDPASYNCEVENT, (int)lp(FD_WRITE, 0));
    compare_all();
    begin("msg_udp_write_wouldblock");
    cpp_obj->UDPSocket = 7;
    std::memcpy(cpp_obj->TransmitBuffers[0].Buffer, "DATA", 4);
    cpp_obj->TransmitBuffers[0].DataLength = 4;
    cpp_obj->TransmitBuffers[0].InUse = true;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 0, 7);
    cnc_tcpip_td_set_tx_slot(rust_obj, 0, "DATA", 4, 4, 1);
    CNC_TCPIP_Sendto_Result_Set(-1);
    cnc_tcpip_td_sendto_result_set(-1);
    CNC_TCPIP_LastError_Set(WSAEWOULDBLOCK);
    cnc_tcpip_td_last_error_set(WSAEWOULDBLOCK);
    cpp_obj->Message_Handler(nullptr, WM_UDPASYNCEVENT, 0, (LONG)lp(FD_WRITE, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_UDPASYNCEVENT, (int)lp(FD_WRITE, 0));
    compare_all();
    begin("msg_udp_write_other_error");
    cpp_obj->UDPSocket = 7;
    std::memcpy(cpp_obj->TransmitBuffers[0].Buffer, "DATA", 4);
    cpp_obj->TransmitBuffers[0].DataLength = 4;
    cpp_obj->TransmitBuffers[0].InUse = true;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 0, 7);
    cnc_tcpip_td_set_tx_slot(rust_obj, 0, "DATA", 4, 4, 1);
    CNC_TCPIP_Sendto_Result_Set(-1);
    cnc_tcpip_td_sendto_result_set(-1);
    CNC_TCPIP_LastError_Set(10054);
    cnc_tcpip_td_last_error_set(10054);
    cpp_obj->Message_Handler(nullptr, WM_UDPASYNCEVENT, 0, (LONG)lp(FD_WRITE, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_UDPASYNCEVENT, (int)lp(FD_WRITE, 0));
    compare_all();
}

void case_message_async() {
    begin("msg_fd_close");
    cpp_obj->ConnectSocket = 22;
    cpp_obj->Async = (HANDLE)0x1234;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 22, 0);
    cnc_tcpip_td_set_async(rust_obj, (void*)0x1234);
    cpp_obj->Message_Handler(nullptr, WM_ASYNCEVENT, 0, (LONG)lp(FD_CLOSE, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_ASYNCEVENT, (int)lp(FD_CLOSE, 0));
    compare_all();
    begin("msg_fd_close_connreset");
    cpp_obj->ConnectSocket = 22;
    cpp_obj->Async = (HANDLE)0x1234;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 22, 0);
    cnc_tcpip_td_set_async(rust_obj, (void*)0x1234);
    cpp_obj->Message_Handler(nullptr, WM_ASYNCEVENT, 0, (LONG)lp(FD_CLOSE, WSAECONNRESET));
    cnc_tcpip_td_message_handler(rust_obj, WM_ASYNCEVENT, (int)lp(FD_CLOSE, WSAECONNRESET));
    compare_all();
    begin("msg_fd_close_error");
    cpp_obj->ConnectSocket = 22;
    cnc_tcpip_td_set_sockets(rust_obj, 0, 22, 0);
    cpp_obj->Message_Handler(nullptr, WM_ASYNCEVENT, 0, (LONG)lp(FD_CLOSE, 5));
    cnc_tcpip_td_message_handler(rust_obj, WM_ASYNCEVENT, (int)lp(FD_CLOSE, 5));
    compare_all();
    begin("msg_fd_connect_ok");
    cpp_obj->Message_Handler(nullptr, WM_ASYNCEVENT, 0, (LONG)lp(FD_CONNECT, 0));
    cnc_tcpip_td_message_handler(rust_obj, WM_ASYNCEVENT, (int)lp(FD_CONNECT, 0));
    compare_all();
    begin("msg_fd_connect_fail");
    cpp_obj->Message_Handler(nullptr, WM_ASYNCEVENT, 0, (LONG)lp(FD_CONNECT, 3));
    cnc_tcpip_td_message_handler(rust_obj, WM_ASYNCEVENT, (int)lp(FD_CONNECT, 3));
    compare_all();
    begin("msg_unknown");
    cpp_obj->Message_Handler(nullptr, 9999, 0, 0);
    cnc_tcpip_td_message_handler(rust_obj, 9999, 0);
    compare_all();
}

void case_global_and_destructor() {
    begin("global_winsock");
    TcpipManagerClass &g = Winsock;
    void *rg = cnc_tcpip_td_global_init();
    long long a[84];
    long long b[84];
    // Snapshot the C++ global through a temporary copy of the layout:
    // reuse snapshot_cpp by pointing cpp_obj at the global storage.
    TcpipManagerClass *saved = cpp_obj;
    cpp_obj = &g;
    snapshot_cpp(a);
    cpp_obj = saved;
    int n = cnc_tcpip_td_snapshot((TcpipManagerClassRust const*)rg, b, 84);
    expect_eq("global_snapshot_len", n, 84);
    for (int i = 0; i < 84; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] global snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
    expect_eq("server_global", Server ? 1 : 0, cnc_tcpip_td_server_get());
    begin("destructor_closes");
    CNC_TCPIP_WsaStartup_Set(0, 0x0101);
    cnc_tcpip_td_wsa_startup_set(0, 0x0101);
    cpp_obj->Init();
    cnc_tcpip_td_init_method(rust_obj);
    CNC_TCPIP_Record_Reset();
    cnc_tcpip_td_record_reset();
    cpp_obj->~TcpipManagerClass();
    cpp_obj = nullptr;
    cnc_tcpip_td_destroy(rust_obj);
    rust_obj = nullptr;
    compare_record();
}

} // namespace

int main() {
    cpp_obj = nullptr;
    rust_obj = nullptr;
    case_ctor();
    case_init_ok();
    case_init_fail();
    case_close();
    case_start_client_numeric();
    case_start_client_resolving();
    case_start_client_failures();
    case_start_server();
    case_write();
    case_read();
    case_copy_and_misc();
    case_close_socket_and_clear_error();
    case_add_client();
    case_message_host();
    case_message_accept();
    case_message_udp();
    case_message_async();
    case_global_and_destructor();
    destroy_current();
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
