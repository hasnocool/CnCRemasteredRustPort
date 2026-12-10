// Differential test: IPXManagerClass from TIBERIANDAWN/IPXMGR.CPP vs the
// cpp2rust translation (`cnc_ipxmgr_td`).
//
// Both halves compile against `cpp/extracted/ipxmgr_td/ipxmgrstub.h`, whose
// dependency classes (ConnManClass, IPXAddressClass, CommBufferClass,
// flattened IPXConnClass/IPXGlobalConnClass, TcpipManagerClass) route
// every external call to the stub ABI (`cnc_ipxmgr_td_*`) implemented by the
// Rust crate. The harness scripts that ABI identically for each half,
// runs the same scenario through an ops table (real C++ methods on one
// side, `cnc_ipxmgr_td_*` wrappers on the other), then compares every
// captured result and the full recorded call log byte for byte.
//
// Build/run manually:
//   cargo build --release -p cnc_ipxmgr_td
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/ipxmgr_td -isystem cpp/win32shim \
//     cpp/harness/ipxmgr_diff.cpp cpp/extracted/ipxmgr_td/ipxmgr_td.cpp \
//     cpp/extracted/ipxmgr_td/ipxmgrstub.cpp \
//     rust/target/release/libcnc_ipxmgr_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ipxmgr_td_diff
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>

#define protected public
#define private public
#include "ipxmgr_td.h"
#undef private
#undef protected

// Rust crate: manager wrappers + scripting + log.
extern "C" {
void *cnc_ipxmgr_td_create(int, int, int, int, unsigned short, unsigned short);
void cnc_ipxmgr_td_destroy(void *);
int cnc_ipxmgr_td_init(void *);
int cnc_ipxmgr_td_is_ipx(void *);
void cnc_ipxmgr_td_set_timing(void *, unsigned long, unsigned long, unsigned long);
int cnc_ipxmgr_td_create_connection(void *, int, char *, const unsigned char *, const unsigned char *);
int cnc_ipxmgr_td_delete_connection(void *, int);
int cnc_ipxmgr_td_num_connections(void *);
int cnc_ipxmgr_td_connection_id(void *, int);
int cnc_ipxmgr_td_connection_name(void *, int, char *, int);
int cnc_ipxmgr_td_connection_address(void *, int, unsigned char *, unsigned char *);
int cnc_ipxmgr_td_connection_index(void *, int);
int cnc_ipxmgr_td_send_global_message(void *, void *, int, int, const unsigned char *, const unsigned char *);
int cnc_ipxmgr_td_get_global_message(void *, void *, int *, unsigned char *, unsigned char *, unsigned short *);
int cnc_ipxmgr_td_send_private_message(void *, void *, int, int, int);
int cnc_ipxmgr_td_get_private_message(void *, void *, int *, int *);
int cnc_ipxmgr_td_service(void *);
int cnc_ipxmgr_td_get_bad_connection(void *);
int cnc_ipxmgr_td_global_num_send(void *);
int cnc_ipxmgr_td_global_num_receive(void *);
int cnc_ipxmgr_td_private_num_send(void *, int);
int cnc_ipxmgr_td_private_num_receive(void *, int);
void cnc_ipxmgr_td_set_socket(void *, unsigned short);
unsigned long cnc_ipxmgr_td_response_time(void *);
unsigned long cnc_ipxmgr_td_global_response_time(void *);
void cnc_ipxmgr_td_reset_response_time(void *);
int cnc_ipxmgr_td_oldest_send(void *, unsigned char *, int);
void cnc_ipxmgr_td_set_bridge(void *, const unsigned char *);
void cnc_ipxmgr_td_configure_debug(void *, int, int, int, char *, int);
void cnc_ipxmgr_td_mono_debug_print(void *, int, int);

void cnc_ipxmgr_td_reset_state();
int cnc_ipxmgr_td_log_copy(char *, int);
void cnc_ipxmgr_td_set_ipx_installed(int);
void cnc_ipxmgr_td_set_connection_number(int);
void cnc_ipxmgr_td_set_game_to_play(int);
void cnc_ipxmgr_td_set_winsock_connected(int);
void cnc_ipxmgr_td_set_special_from_wchat(int);
void cnc_ipxmgr_td_set_start_listening_result(int);
void cnc_ipxmgr_td_set_stop_listening_result(int);
void cnc_ipxmgr_td_script_queue(int, int, int, int, unsigned long);
void cnc_ipxmgr_td_script_conn(int, int, int, int, int);
void cnc_ipxmgr_td_script_conn_get_data(int, const unsigned char *, int);
void cnc_ipxmgr_td_script_global(int, int, int, int);
void cnc_ipxmgr_td_script_global_get(int, const unsigned char *, int, const unsigned char *, unsigned short);
void cnc_ipxmgr_td_script_get_send(int, int, int, unsigned char, unsigned int, unsigned long, const unsigned char *, int);
void cnc_ipxmgr_td_winsock_push_packet(const unsigned char *, int);
}

namespace {

int checks = 0;
int failures = 0;

void check_int(long cppv, long rustv, const char *what) {
    checks++;
    if (cppv != rustv) {
        std::printf("FAIL %s: cpp=%ld rust=%ld\n", what, cppv, rustv);
        failures++;
    }
}
void check_bytes(const unsigned char *cppv, const unsigned char *rustv, int n, const char *what) {
    checks++;
    if (std::memcmp(cppv, rustv, n) != 0) {
        std::printf("FAIL %s: bytes differ\n", what);
        failures++;
    }
}
void check_str(const char *cppv, const char *rustv, const char *what) {
    checks++;
    if (std::strcmp(cppv, rustv) != 0) {
        std::printf("FAIL %s: cpp='%s' rust='%s'\n", what, cppv, rustv);
        failures++;
    }
}

// Ops table: same signatures both halves.
struct Ops {
    void *(*create)(int, int, int, int, unsigned short, unsigned short);
    void (*destroy)(void *);
    int (*init)(void *);
    int (*is_ipx)(void *);
    void (*set_timing)(void *, unsigned long, unsigned long, unsigned long);
    int (*create_connection)(void *, int, char *, const unsigned char *, const unsigned char *);
    int (*delete_connection)(void *, int);
    int (*num_connections)(void *);
    int (*connection_id)(void *, int);
    int (*connection_name)(void *, int, char *, int);
    int (*connection_address)(void *, int, unsigned char *, unsigned char *);
    int (*connection_index)(void *, int);
    int (*send_global)(void *, void *, int, int, const unsigned char *, const unsigned char *);
    int (*get_global)(void *, void *, int *, unsigned char *, unsigned char *, unsigned short *);
    int (*send_private)(void *, void *, int, int, int);
    int (*get_private)(void *, void *, int *, int *);
    int (*service)(void *);
    int (*get_bad_connection)(void *);
    int (*global_num_send)(void *);
    int (*global_num_receive)(void *);
    int (*private_num_send)(void *, int);
    int (*private_num_receive)(void *, int);
    void (*set_socket)(void *, unsigned short);
    unsigned long (*response_time)(void *);
    unsigned long (*global_response_time)(void *);
    void (*reset_response_time)(void *);
    int (*oldest_send)(void *, unsigned char *, int);
    void (*set_bridge)(void *, const unsigned char *);
    void (*configure_debug)(void *, int, int, int, char *, int);
    void (*mono_debug_print)(void *, int, int);
};

IPXManagerClass *as_mgr(void *h) { return static_cast<IPXManagerClass *>(h); }

void *cpp_create(int a, int b, int c, int d, unsigned short s, unsigned short p) {
    return new IPXManagerClass(a, b, c, d, s, p);
}
void cpp_destroy(void *h) { delete as_mgr(h); }
int cpp_create_connection(void *h, int id, char *name, const unsigned char *net, const unsigned char *node) {
    IPXAddressClass addr;
    addr.Set_Address(const_cast<unsigned char *>(net), const_cast<unsigned char *>(node));
    return as_mgr(h)->Create_Connection(id, name, &addr);
}
int cpp_connection_name(void *h, int id, char *out, int cap) {
    char *p = as_mgr(h)->Connection_Name(id);
    if (!p) return 0;
    std::snprintf(out, cap, "%s", p);
    return 1;
}
int cpp_connection_address(void *h, int id, unsigned char *net, unsigned char *node) {
    IPXAddressClass *p = as_mgr(h)->Connection_Address(id);
    if (!p) return 0;
    p->Get_Address(net, node);
    return 1;
}
int cpp_send_global(void *h, void *buf, int len, int ack, const unsigned char *net, const unsigned char *node) {
    if (!net) return as_mgr(h)->Send_Global_Message(buf, len, ack, NULL);
    IPXAddressClass addr;
    addr.Set_Address(const_cast<unsigned char *>(net), const_cast<unsigned char *>(node));
    return as_mgr(h)->Send_Global_Message(buf, len, ack, &addr);
}
int cpp_get_global(void *h, void *buf, int *len, unsigned char *net, unsigned char *node, unsigned short *prod) {
    IPXAddressClass addr;
    unsigned short p = 0;
    int rc = as_mgr(h)->Get_Global_Message(buf, len, &addr, &p);
    if (rc) {
        addr.Get_Address(net, node);
        *prod = p;
    }
    return rc;
}
int cpp_oldest_send(void *h, unsigned char *out, int cap) {
    void *p = as_mgr(h)->Oldest_Send();
    if (!p) return -1;
    std::memcpy(out, p, cap);
    return cap;
}
void cpp_configure_debug(void *h, int idx, int off, int size, char *first, int maxnames) {
    char *names[] = {first};
    as_mgr(h)->Configure_Debug(idx, off, size, names, maxnames);
}

const Ops CPP_OPS = {
    cpp_create, cpp_destroy,
    [](void *h) { return as_mgr(h)->Init(); },
    [](void *h) { return as_mgr(h)->Is_IPX(); },
    [](void *h, unsigned long a, unsigned long b, unsigned long c) { as_mgr(h)->Set_Timing(a, b, c); },
    cpp_create_connection,
    [](void *h, int id) { return as_mgr(h)->Delete_Connection(id) ? 1 : 0; },
    [](void *h) { return as_mgr(h)->Num_Connections(); },
    [](void *h, int i) { return as_mgr(h)->Connection_ID(i); },
    cpp_connection_name, cpp_connection_address,
    [](void *h, int id) { return as_mgr(h)->Connection_Index(id); },
    cpp_send_global, cpp_get_global,
    [](void *h, void *b, int l, int a, int c) { return as_mgr(h)->Send_Private_Message(b, l, a, c); },
    [](void *h, void *b, int *l, int *c) { return as_mgr(h)->Get_Private_Message(b, l, c); },
    [](void *h) { return as_mgr(h)->Service(); },
    [](void *h) { return as_mgr(h)->Get_Bad_Connection(); },
    [](void *h) { return as_mgr(h)->Global_Num_Send(); },
    [](void *h) { return as_mgr(h)->Global_Num_Receive(); },
    [](void *h, int id) { return as_mgr(h)->Private_Num_Send(id); },
    [](void *h, int id) { return as_mgr(h)->Private_Num_Receive(id); },
    [](void *h, unsigned short s) { as_mgr(h)->Set_Socket(s); },
    [](void *h) { return (unsigned long)as_mgr(h)->Response_Time(); },
    [](void *h) { return (unsigned long)as_mgr(h)->Global_Response_Time(); },
    [](void *h) { as_mgr(h)->Reset_Response_Time(); },
    cpp_oldest_send,
    [](void *h, const unsigned char *n) { as_mgr(h)->Set_Bridge(const_cast<unsigned char *>(n)); },
    cpp_configure_debug,
    [](void *h, int i, int r) { as_mgr(h)->Mono_Debug_Print(i, r); },
};

const Ops RUST_OPS = {
    cnc_ipxmgr_td_create, cnc_ipxmgr_td_destroy, cnc_ipxmgr_td_init, cnc_ipxmgr_td_is_ipx,
    cnc_ipxmgr_td_set_timing, cnc_ipxmgr_td_create_connection, cnc_ipxmgr_td_delete_connection,
    cnc_ipxmgr_td_num_connections, cnc_ipxmgr_td_connection_id, cnc_ipxmgr_td_connection_name,
    cnc_ipxmgr_td_connection_address, cnc_ipxmgr_td_connection_index,
    cnc_ipxmgr_td_send_global_message, cnc_ipxmgr_td_get_global_message,
    cnc_ipxmgr_td_send_private_message, cnc_ipxmgr_td_get_private_message,
    cnc_ipxmgr_td_service, cnc_ipxmgr_td_get_bad_connection,
    cnc_ipxmgr_td_global_num_send, cnc_ipxmgr_td_global_num_receive,
    cnc_ipxmgr_td_private_num_send, cnc_ipxmgr_td_private_num_receive,
    cnc_ipxmgr_td_set_socket, cnc_ipxmgr_td_response_time, cnc_ipxmgr_td_global_response_time,
    cnc_ipxmgr_td_reset_response_time, cnc_ipxmgr_td_oldest_send, cnc_ipxmgr_td_set_bridge,
    cnc_ipxmgr_td_configure_debug, cnc_ipxmgr_td_mono_debug_print,
};

struct Results {
    int is_ipx, init_rc, cc1, cc2, num_conn, id0, id1, id_bad, name_found, addr_found;
    int idx9, idx77, sg1, sg2, gg_rc, gg_len, sp1, sp_all, gp_rc, gp_len, gp_conn;
    int gns, gnr, pns_all, pns9, pns77, pnr_all, pnr6, service_rc, bad_conn, oldest_rc;
    int del1, num_after_del;
    unsigned long resp, global_resp;
    unsigned short gg_product;
    char name[64];
    unsigned char addr_net[4], addr_node[6];
    unsigned char gg_data[64], gg_net[4], gg_node[6];
    unsigned char gp_data[64];
    unsigned char oldest[64];
    Results() : is_ipx(0), init_rc(0), cc1(0), cc2(0), num_conn(0), id0(0), id1(0),
        id_bad(0), name_found(0), addr_found(0), idx9(0), idx77(0), sg1(0), sg2(0),
        gg_rc(0), gg_len(0), sp1(0), sp_all(0), gp_rc(0), gp_len(0), gp_conn(0),
        gns(0), gnr(0), pns_all(0), pns9(0), pns77(0), pnr_all(0), pnr6(0),
        service_rc(0), bad_conn(0), oldest_rc(0), del1(0), num_after_del(0),
        resp(0), global_resp(0), gg_product(0) {
        std::memset(name, 0, sizeof(name));
        std::memset(addr_net, 0, sizeof(addr_net));
        std::memset(addr_node, 0, sizeof(addr_node));
        std::memset(gg_data, 0, sizeof(gg_data));
        std::memset(gg_net, 0, sizeof(gg_net));
        std::memset(gg_node, 0, sizeof(gg_node));
        std::memset(gp_data, 0, sizeof(gp_data));
        std::memset(oldest, 0, sizeof(oldest));
    }
};

void arm_scenario(int scenario) {
    cnc_ipxmgr_td_set_connection_number(7);
    cnc_ipxmgr_td_set_stop_listening_result(1);
    if (scenario == 0) {  // not installed
        cnc_ipxmgr_td_set_ipx_installed(0);
        cnc_ipxmgr_td_set_game_to_play(0);
        cnc_ipxmgr_td_set_start_listening_result(1);
    } else if (scenario == 1) {  // full normal
        cnc_ipxmgr_td_set_ipx_installed(1);
        cnc_ipxmgr_td_set_game_to_play(0);
        cnc_ipxmgr_td_set_start_listening_result(1);
        cnc_ipxmgr_td_set_winsock_connected(1);
        cnc_ipxmgr_td_set_special_from_wchat(0);
        cnc_ipxmgr_td_script_queue(0, 2, 4, 3, 11);
        cnc_ipxmgr_td_script_queue(1, 1, 4, 2, 22);
        cnc_ipxmgr_td_script_queue(2, 5, 5, 0, 33);
        cnc_ipxmgr_td_script_conn(1, 1, 1, 1, 1);
        cnc_ipxmgr_td_script_conn(2, 1, 0, 1, 1);
        cnc_ipxmgr_td_script_conn_get_data(1, (const unsigned char *)"RECV", 4);
        cnc_ipxmgr_td_script_global(0, 1, 1, 1);
        const unsigned char gaddr[10] = {10, 0, 0, 1, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff};
        cnc_ipxmgr_td_script_global_get(0, (const unsigned char *)"GLOBAL", 6, gaddr, 0xaa01);
        unsigned char oldest1[64];
        std::memset(oldest1, 0, sizeof(oldest1));
        std::memcpy(oldest1, "OLDEST1", 7);
        cnc_ipxmgr_td_script_get_send(1, 0, 1, 0, 0, 50, oldest1, 64);
        unsigned char skipme[64];
        std::memset(skipme, 0, sizeof(skipme));
        std::memcpy(skipme, "SKIPME", 6);
        cnc_ipxmgr_td_script_get_send(2, 0, 1, 1, 0, 10, skipme, 64);
        unsigned char pkt_global[24];
        std::memset(pkt_global, 0, sizeof(pkt_global));
        pkt_global[0] = 0x35; pkt_global[1] = 0x12;  // GLOBAL_MAGICNUM LE
        pkt_global[2] = 7;
        cnc_ipxmgr_td_winsock_push_packet(pkt_global, 24);
        unsigned char pkt_priv[20];
        std::memset(pkt_priv, 0, sizeof(pkt_priv));
        pkt_priv[0] = 0x01; pkt_priv[1] = 0xaa;  // ProductID 0xaa01 LE
        pkt_priv[2] = 9;
        cnc_ipxmgr_td_winsock_push_packet(pkt_priv, 20);
        unsigned char pkt_unknown[12];
        std::memset(pkt_unknown, 0, sizeof(pkt_unknown));
        pkt_unknown[0] = 0x99; pkt_unknown[1] = 0x99;
        cnc_ipxmgr_td_winsock_push_packet(pkt_unknown, 12);
    } else if (scenario == 2) {  // GAME_INTERNET pretends IPX
        cnc_ipxmgr_td_set_ipx_installed(0);
        cnc_ipxmgr_td_set_game_to_play(4);
        cnc_ipxmgr_td_set_start_listening_result(1);
        cnc_ipxmgr_td_script_global(0, 1, 1, 0);
    } else {  // start listening fails
        cnc_ipxmgr_td_set_ipx_installed(1);
        cnc_ipxmgr_td_set_game_to_play(0);
        cnc_ipxmgr_td_set_start_listening_result(0);
    }
}

Results run_scenario(const Ops &ops, int scenario) {
    Results r;
    const unsigned char netA[4] = {0x11, 0x11, 0x11, 0x11};
    const unsigned char nodeA[6] = {0x22, 0x22, 0x22, 0x22, 0x22, 0x22};
    const unsigned char netB[4] = {1, 1, 1, 1};
    const unsigned char nodeB[6] = {1, 1, 1, 1, 1, 1};
    void *h = ops.create(500, 400, 4, 6, 0x1234, 0xaa01);
    r.is_ipx = ops.is_ipx(h);
    r.init_rc = ops.init(h);
    if (scenario == 1) {
        ops.set_timing(h, 3, 9, 77);
        char name1[] = "ALICE";
        char name2[] = "BOB";
        r.cc1 = ops.create_connection(h, 5, name1, netA, nodeA);
        r.cc2 = ops.create_connection(h, 9, name2, netB, nodeB);
        r.num_conn = ops.num_connections(h);
        r.id0 = ops.connection_id(h, 0);
        r.id1 = ops.connection_id(h, 1);
        r.id_bad = ops.connection_id(h, 5);
        r.name_found = ops.connection_name(h, 9, r.name, sizeof(r.name));
        r.addr_found = ops.connection_address(h, 5, r.addr_net, r.addr_node);
        r.idx9 = ops.connection_index(h, 9);
        r.idx77 = ops.connection_index(h, 77);
        unsigned char buf[64];
        std::memset(buf, 0, sizeof(buf));
        std::memcpy(buf, "HELLO", 5);
        r.sg1 = ops.send_global(h, buf, 5, 1, netA, nodeA);
        r.sg2 = ops.send_global(h, buf, 5, 0, NULL, NULL);
        int glen = 64;
        r.gg_rc = ops.get_global(h, r.gg_data, &glen, r.gg_net, r.gg_node, &r.gg_product);
        r.gg_len = glen;
        std::memcpy(buf, "PRIV", 4);
        r.sp1 = ops.send_private(h, buf, 4, 1, 9);
        r.sp_all = ops.send_private(h, buf, 4, 1, -1);
        int plen = 64;
        r.gp_rc = ops.get_private(h, r.gp_data, &plen, &r.gp_conn);
        r.gp_len = plen;
        r.gns = ops.global_num_send(h);
        r.gnr = ops.global_num_receive(h);
        r.pns_all = ops.private_num_send(h, -1);
        r.pns9 = ops.private_num_send(h, 9);
        r.pns77 = ops.private_num_send(h, 77);
        r.pnr_all = ops.private_num_receive(h, -1);
        r.pnr6 = ops.private_num_receive(h, 5);
        r.resp = ops.response_time(h);
        r.global_resp = ops.global_response_time(h);
        ops.reset_response_time(h);
        r.oldest_rc = ops.oldest_send(h, r.oldest, 64);
        const unsigned char bridge[4] = {0xde, 0xad, 0xbe, 0xef};
        ops.set_bridge(h, bridge);
        char dbgname[] = "ZERO";
        ops.configure_debug(h, -1, 2, 1, dbgname, 2);
        ops.configure_debug(h, 1, 3, 2, dbgname, 2);
        r.service_rc = ops.service(h);
        r.bad_conn = ops.get_bad_connection(h);
        ops.mono_debug_print(h, -1, 1);
        ops.mono_debug_print(h, 0, 0);
        r.del1 = ops.delete_connection(h, 9);
        r.num_after_del = ops.num_connections(h);
    } else if (scenario == 2) {
        unsigned char buf[8] = {1, 2, 3, 4, 5, 0, 0, 0};
        r.sg1 = ops.send_global(h, buf, 5, 1, NULL, NULL);
    }
    ops.destroy(h);
    return r;
}

void compare_results(const Results &c, const Results &r, const char *what) {
    check_int(c.is_ipx, r.is_ipx, what);
    check_int(c.init_rc, r.init_rc, what);
    check_int(c.cc1, r.cc1, what);
    check_int(c.cc2, r.cc2, what);
    check_int(c.num_conn, r.num_conn, what);
    check_int(c.id0, r.id0, what);
    check_int(c.id1, r.id1, what);
    check_int(c.id_bad, r.id_bad, what);
    check_int(c.name_found, r.name_found, what);
    check_int(c.addr_found, r.addr_found, what);
    check_int(c.idx9, r.idx9, what);
    check_int(c.idx77, r.idx77, what);
    check_int(c.sg1, r.sg1, what);
    check_int(c.sg2, r.sg2, what);
    check_int(c.gg_rc, r.gg_rc, what);
    check_int(c.gg_len, r.gg_len, what);
    check_int(c.gg_product, r.gg_product, what);
    check_int(c.sp1, r.sp1, what);
    check_int(c.sp_all, r.sp_all, what);
    check_int(c.gp_rc, r.gp_rc, what);
    check_int(c.gp_len, r.gp_len, what);
    check_int(c.gp_conn, r.gp_conn, what);
    check_int(c.gns, r.gns, what);
    check_int(c.gnr, r.gnr, what);
    check_int(c.pns_all, r.pns_all, what);
    check_int(c.pns9, r.pns9, what);
    check_int(c.pns77, r.pns77, what);
    check_int(c.pnr_all, r.pnr_all, what);
    check_int(c.pnr6, r.pnr6, what);
    check_int((long)c.resp, (long)r.resp, what);
    check_int((long)c.global_resp, (long)r.global_resp, what);
    check_int(c.service_rc, r.service_rc, what);
    check_int(c.bad_conn, r.bad_conn, what);
    check_int(c.oldest_rc, r.oldest_rc, what);
    check_int(c.del1, r.del1, what);
    check_int(c.num_after_del, r.num_after_del, what);
    check_str(c.name, r.name, what);
    check_bytes(c.addr_net, r.addr_net, 4, what);
    check_bytes(c.addr_node, r.addr_node, 6, what);
    check_bytes(c.gg_data, r.gg_data, 64, what);
    check_bytes(c.gg_net, r.gg_net, 4, what);
    check_bytes(c.gg_node, r.gg_node, 6, what);
    check_bytes(c.gp_data, r.gp_data, 64, what);
    check_bytes(c.oldest, r.oldest, 64, what);
}

std::string run_half(const Ops &ops, int scenario, Results &out) {
    cnc_ipxmgr_td_reset_state();
    arm_scenario(scenario);
    out = run_scenario(ops, scenario);
    static char logbuf[65536];
    cnc_ipxmgr_td_log_copy(logbuf, sizeof(logbuf));
    return std::string(logbuf);
}

void compare_logs(const std::string &c, const std::string &r, int scenario) {
    checks++;
    if (c == r) return;
    failures++;
    std::printf("FAIL log scenario %d\n", scenario);
    // Print first differing line.
    size_t ci = 0, ri = 0;
    int line = 0;
    while (ci < c.size() && ri < r.size()) {
        size_t cn = c.find('\n', ci), rn = r.find('\n', ri);
        std::string cl = c.substr(ci, cn - ci), rl = r.substr(ri, rn - ri);
        if (cl != rl) {
            std::printf("  line %d:\n    cpp:  %s\n    rust: %s\n", line, cl.c_str(), rl.c_str());
            return;
        }
        ci = cn + 1; ri = rn + 1; line++;
    }
    std::printf("  cpp %zu bytes, rust %zu bytes (prefix equal)\n", c.size(), r.size());
    std::printf("  cpp tail: %.200s\n  rust tail: %.200s\n", c.c_str() + ci, r.c_str() + ri);
}

} // namespace

int main() {
    for (int s = 0; s < 4; s++) {
        Results rcpp, rrust;
        std::string lcpp = run_half(CPP_OPS, s, rcpp);
        std::string lrust = run_half(RUST_OPS, s, rrust);
        compare_results(rcpp, rrust, "scenario results");
        compare_logs(lcpp, lrust, s);
    }
    std::printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
