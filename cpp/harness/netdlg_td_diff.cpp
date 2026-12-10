// Differential test: the live TIBERIANDAWN/NETDLG.CPP dialogs vs the
// cpp2rust translation.
//
// `NETDLG.CPP` (5433 lines) includes `function.h`, `tcpip.h` and
// `ccdde.h`. Measured with `tools/measure_units.py --defines shipped`:
// 2733 own live lines -- the TD body is compiled in, unlike the Red
// Alert twin's six `//PG` stubs over an `#if (0)` body. The closure
// (`cpp/extracted/netdlg_td/netdlgstub_td.h`/`.cpp`) supplies the
// flattened gadget hierarchy over a scripted Input queue, the
// IPX/TCPIP/DDE recorders over scripted global-packet queues, the
// multiplayer globals and the window layer, translated with the unit
// so both halves run the same closure.
//
// The dialog helpers (Net_Join_Dialog, Get_Join_Responses, ...) are
// `static` in the shipped file, so this harness unity-includes
// `netdlg_td.cpp` for the C++ side and drives the Rust side through
// the `cnc_netdlg_td_*` C ABI in `rust/cnc_netdlg_td/src/lib.rs`.
// Every scenario resets both stub closures, applies the same setup
// to both sides (C++ globals directly, Rust globals through the
// stub_* ABI setters), runs the same calls, and compares returns,
// recorder counters and the multiplayer globals.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -DENGLISH -DWIN32 \
//     -Icpp/extracted/netdlg_td -isystem cpp/win32shim \
//     cpp/harness/netdlg_td_diff.cpp \
//     cpp/extracted/netdlg_td/netdlgstub_td.cpp \
//     rust/target/release/libcnc_netdlg_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_netdlg_td_diff
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "netdlg_td.cpp"

// C ABI of the Rust translation.
extern "C" {
int cnc_netdlg_td_init_network(void);
void cnc_netdlg_td_shutdown_network(void);
int cnc_netdlg_td_process_global_packet(GlobalPacketType *packet, IPXAddressClass *address);
void cnc_netdlg_td_destroy_connection(int id, int error);
int cnc_netdlg_td_remote_connect(void);
int cnc_netdlg_td_server_remote_connect(void);
int cnc_netdlg_td_client_remote_connect(void);
unsigned long cnc_netdlg_td_compute_name_crc(char *name);
void cnc_netdlg_td_net_reconnect_dialog(int reconn, int fresh, int oldest_index, unsigned long timeval);
void cnc_netdlg_td_wait_for_focus(void);
void cnc_netdlg_td_clear_game_list(ListClass *list);
void cnc_netdlg_td_clear_player_list(ListClass *list);
int cnc_netdlg_td_request_to_join(char *playername, int join_index, ListClass *playerlist, int house, int color);
void cnc_netdlg_td_send_join_queries(int curgame, int gamenow, int playernow);
int cnc_netdlg_td_get_join_responses(int *joinstate, ListClass *gamelist, ColorListClass *playerlist, int join_index);
int cnc_netdlg_td_get_newgame_responses(ColorListClass *playerlist);
int cnc_netdlg_td_net_join_dialog(void);
int cnc_netdlg_td_net_new_dialog(void);
int cnc_netdlg_td_net_fake_new_dialog(void);
int cnc_netdlg_td_net_fake_join_dialog(void);
void cnc_netdlg_td_stub_reset(void);
void cnc_netdlg_td_stub_push_key(int key);
void cnc_netdlg_td_stub_push_global_packet(GlobalPacketType const *packet, IPXAddressClass const *address);
void cnc_netdlg_td_stub_set_tick(long now);
void cnc_netdlg_td_stub_set_mouse_state(int count);
void cnc_netdlg_td_stub_set_focus_after(int count);
unsigned long cnc_netdlg_td_global_packet_size(void);
unsigned long cnc_netdlg_td_node_name_size(void);
unsigned long cnc_netdlg_td_ipx_address_size(void);
unsigned long cnc_netdlg_td_list_class_size(void);
unsigned long cnc_netdlg_td_color_list_size(void);
void cnc_netdlg_td_stub_set_int(int which, int value);
int cnc_netdlg_td_stub_get_int(int which);
void cnc_netdlg_td_stub_set_u64(int which, unsigned long value);
unsigned long cnc_netdlg_td_stub_get_u64(int which);
void cnc_netdlg_td_stub_set_mplayer_name(char const *s);
void cnc_netdlg_td_stub_set_mplayer_game_name(char const *s);
int cnc_netdlg_td_stub_get_mplayer_name(char *out, unsigned long len);
int cnc_netdlg_td_stub_get_mplayer_game_name(char *out, unsigned long len);
void cnc_netdlg_td_stub_set_mplayer_id(int i, int v);
int cnc_netdlg_td_stub_get_mplayer_id(int i);
void cnc_netdlg_td_stub_set_mplayer_house_arr(int i, int v);
int cnc_netdlg_td_stub_get_mplayer_house_arr(int i);
void cnc_netdlg_td_stub_set_mplayer_name_arr(int i, char const *s);
int cnc_netdlg_td_stub_get_mplayer_name_arr(int i, char *out, unsigned long len);
void cnc_netdlg_td_stub_set_their_process_time(int i, int v);
int cnc_netdlg_td_stub_get_their_process_time(int i);
int cnc_netdlg_td_stub_house_is_human(int h);
int cnc_netdlg_td_stub_house_is_started(int h);
void cnc_netdlg_td_stub_set_house_flags(int h, int human, int started);
int cnc_netdlg_td_stub_ipx_send_calls(void);
int cnc_netdlg_td_stub_ipx_last_ack(void);
int cnc_netdlg_td_stub_ipx_last_len(void);
int cnc_netdlg_td_stub_ipx_last_sent_command(void);
int cnc_netdlg_td_stub_ipx_last_sent_name(char *out, unsigned long len);
int cnc_netdlg_td_stub_ipx_last_sent_gameinfo_isopen(void);
unsigned long cnc_netdlg_td_stub_ipx_last_sent_gameinfo_version(void);
int cnc_netdlg_td_stub_ipx_last_sent_player_house(void);
int cnc_netdlg_td_stub_ipx_last_sent_player_color(void);
unsigned long cnc_netdlg_td_stub_ipx_last_sent_player_namecrc(void);
int cnc_netdlg_td_stub_ipx_service_calls(void);
int cnc_netdlg_td_stub_ipx_timing_retry(void);
int cnc_netdlg_td_stub_ipx_timing_max_retries(void);
int cnc_netdlg_td_stub_ipx_timing_timeout(void);
int cnc_netdlg_td_stub_ipx_bridge_num(unsigned char *out, unsigned long len);
int cnc_netdlg_td_stub_ipx_create_calls(void);
int cnc_netdlg_td_stub_ipx_last_create_id(void);
int cnc_netdlg_td_stub_ipx_last_create_name(char *out, unsigned long len);
int cnc_netdlg_td_stub_ipx_delete_calls(void);
int cnc_netdlg_td_stub_ipx_last_delete_id(void);
int cnc_netdlg_td_stub_ipx_get_calls(void);
int cnc_netdlg_td_stub_messages_add_calls(void);
int cnc_netdlg_td_stub_messages_last_message(char *out, unsigned long len);
int cnc_netdlg_td_stub_messages_last_color(void);
int cnc_netdlg_td_stub_messages_last_timeout(void);
int cnc_netdlg_td_stub_messages_last_magic(void);
int cnc_netdlg_td_stub_messages_last_crc(void);
int cnc_netdlg_td_stub_messages_editing(void);
int cnc_netdlg_td_stub_messages_draw_calls(void);
int cnc_netdlg_td_stub_messages_input_calls(void);
int cnc_netdlg_td_stub_messages_manage_calls(void);
int cnc_netdlg_td_stub_messages_add_edit_calls(void);
int cnc_netdlg_td_stub_games_count(void);
int cnc_netdlg_td_stub_players_count(void);
void cnc_netdlg_td_stub_add_game(char const *name, int isopen, unsigned long version, unsigned long lasttime, unsigned char const *net, unsigned char const *node);
void cnc_netdlg_td_stub_add_player(char const *name, int house, int color, int id, unsigned char const *net, unsigned char const *node);
int cnc_netdlg_td_stub_game_name(int i, char *out, unsigned long len);
int cnc_netdlg_td_stub_game_isopen(int i);
unsigned long cnc_netdlg_td_stub_game_version(int i);
unsigned long cnc_netdlg_td_stub_game_lasttime(int i);
int cnc_netdlg_td_stub_player_name(int i, char *out, unsigned long len);
int cnc_netdlg_td_stub_player_house(int i);
int cnc_netdlg_td_stub_player_color(int i);
int cnc_netdlg_td_stub_player_id(int i);
void cnc_netdlg_td_stub_scenario_add(char const *name, int filenum);
int cnc_netdlg_td_stub_scenarios_count(void);
int cnc_netdlg_td_stub_gpacket_command(void);
int cnc_netdlg_td_stub_gpacket_name(char *out, unsigned long len);
void cnc_netdlg_td_stub_alloc_meta(void);
int cnc_netdlg_td_stub_meta_is_null(void);
int cnc_netdlg_td_stub_read_settings_calls(void);
int cnc_netdlg_td_stub_write_settings_calls(void);
int cnc_netdlg_td_stub_messagebox_calls(void);
int cnc_netdlg_td_stub_messagebox_last_text(void);
int cnc_netdlg_td_stub_messagebox_last_caption(void);
int cnc_netdlg_td_stub_debug_calls(void);
int cnc_netdlg_td_stub_debug_last(char *out, unsigned long len);
int cnc_netdlg_td_stub_print_calls(void);
int cnc_netdlg_td_stub_print_last_text(char *out, unsigned long len);
int cnc_netdlg_td_stub_print_last_x(void);
int cnc_netdlg_td_stub_print_last_y(void);
int cnc_netdlg_td_stub_print_last_fore(void);
int cnc_netdlg_td_stub_print_last_back(void);
int cnc_netdlg_td_stub_print_last_flags(void);
int cnc_netdlg_td_stub_dialogbox_calls(void);
int cnc_netdlg_td_stub_drawbox_calls(void);
int cnc_netdlg_td_stub_loadtitle_calls(void);
int cnc_netdlg_td_stub_setpalette_calls(void);
int cnc_netdlg_td_stub_blit_calls(void);
int cnc_netdlg_td_stub_showmouse_calls(void);
int cnc_netdlg_td_stub_hidemouse_calls(void);
int cnc_netdlg_td_stub_callback_calls(void);
int cnc_netdlg_td_stub_focus_checks(void);
int cnc_netdlg_td_stub_showwindow_calls(void);
int cnc_netdlg_td_stub_setforeground_calls(void);
int cnc_netdlg_td_stub_senddde_calls(void);
long cnc_netdlg_td_stub_tick_now(void);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

void check_strong(char const *c, char const *r, char const *what, int index) {
	checks++;
	if (strcmp(c, r) != 0) {
		std::printf("FAIL %s (case %d): C++ '%s' vs Rust '%s'\n", what, index, c, r);
		failures++;
	}
}

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void reset_both() {
	Stub_ResetAll();
	cnc_netdlg_td_stub_reset();
}

char *dup_str(char const *s) {
	char *p = (char *)malloc(strlen(s) + 1);
	strcpy(p, s);
	return p;
}

void set_fixed(char *dst, char const *s, int maxlen) {
	memset(dst, 0, maxlen);
	strncpy(dst, s, maxlen - 1);
}

// stub_set_int selectors (mirror rust/cnc_netdlg_td/src/lib.rs).
enum {
	SI_COUNT = 0, SI_COLORIDX = 1, SI_PREFCOLOR = 2, SI_HOUSE = 3,
	SI_LOCALID = 4, SI_BASES = 5, SI_CREDITS = 6, SI_TIBERIUM = 7,
	SI_GOODIES = 8, SI_GHOSTS = 9, SI_SOLO = 10, SI_UNITCOUNT = 11,
	SI_SCENARIOIDX = 12, SI_SCENARIO = 13, SI_BUILDLEVEL = 14, SI_SEED = 15,
	SI_ISBRIDGE = 16, SI_NETOPEN = 17, SI_NETSTEALTH = 18, SI_FOCUS = 19,
	SI_INMAINLOOP = 20, SI_ISV107 = 21, SI_GAMETOPLAY = 22,
	SI_SPECIAL_CTF = 23, SI_SPECIAL_TGROWTH = 24, SI_SPECIAL_TSPREAD = 25,
	SI_GAMESPEED = 26, SI_VERSION = 27, SI_IPXINIT = 28, SI_IPXNUMSEND = 29,
	SI_WINSOCK = 30, SI_SPAWNWCHAT = 31, SI_SENDDDE = 32,
	SI_SEENW = 33, SI_SEENH = 34, SI_MPLAYERMAX = 35, SI_GAMESTATS = 36,
	SI_SURFACES = 37, SI_IPXCREATE = 38
};

GlobalPacketType make_packet(int command, char const *name) {
	GlobalPacketType p;
	memset(&p, 0, sizeof(p));
	p.Command = (NetCommandType)command;
	set_fixed(p.Name, name, MPLAYER_NAME_MAX);
	return p;
}

IPXAddressClass make_addr(unsigned char net0, unsigned char node0) {
	IPXAddressClass a;
	memset(&a, 0, sizeof(a));
	a.NetworkNumber[0] = net0;
	a.NodeAddress[0] = node0;
	return a;
}

} // namespace

int main() {
	int index = 0;
	char buf_c[256];
	char buf_r[256];

	std::printf("==> struct sizes agree (ABI layout)\n");
	{
		check_eq((long)sizeof(GlobalPacketType), (long)cnc_netdlg_td_global_packet_size(), "GlobalPacketType size", index++);
		check_eq((long)sizeof(NodeNameType), (long)cnc_netdlg_td_node_name_size(), "NodeNameType size", index++);
		check_eq((long)sizeof(IPXAddressClass), (long)cnc_netdlg_td_ipx_address_size(), "IPXAddressClass size", index++);
		check_eq((long)sizeof(ListClass), (long)cnc_netdlg_td_list_class_size(), "ListClass size", index++);
		check_eq((long)sizeof(ColorListClass), (long)cnc_netdlg_td_color_list_size(), "ColorListClass size", index++);
	}

	std::printf("==> Compute_Name_CRC\n");
	{
		char const *inputs[] = {"", "A", "abc", "GameName", "MixedCASE123",
			"a b!@# $%^", "abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ab"};
		for (char const *s : inputs) {
			char copy_c[96];
			char copy_r[96];
			strcpy(copy_c, s);
			strcpy(copy_r, s);
			unsigned long c = Compute_Name_CRC(copy_c);
			unsigned long r = cnc_netdlg_td_compute_name_crc(copy_r);
			check_eq((long)c, (long)r, "Compute_Name_CRC agrees", index++);
			check_strong(copy_c, copy_r, "Compute_Name_CRC uppercases its copy", index++);
		}
		// Empty string: CRC stays 0 on both sides.
		check_eq(0, (long)Compute_Name_CRC((char *)""), "empty CRC is 0 (C++)", index++);
	}

	std::printf("==> Process_Global_Packet\n");
	{
		reset_both();
		strcpy(MPlayerName, "Alice");
		strcpy(MPlayerGameName, "AliceGame");
		MPlayerHouse = HOUSE_BAD;
		MPlayerColorIdx = 3;
		NetOpen = false; // QUERY_GAME answered only when closed or owner-named
		NetStealth = false;
		cnc_netdlg_td_stub_set_mplayer_name("Alice");
		cnc_netdlg_td_stub_set_mplayer_game_name("AliceGame");
		cnc_netdlg_td_stub_set_int(SI_HOUSE, HOUSE_BAD);
		cnc_netdlg_td_stub_set_int(SI_COLORIDX, 3);
		cnc_netdlg_td_stub_set_int(SI_NETOPEN, 0);
		cnc_netdlg_td_stub_set_int(SI_NETSTEALTH, 0);
		cnc_netdlg_td_stub_set_int(SI_ISV107, 0);

		IPXAddressClass addr = make_addr(9, 7);
		// QUERY_GAME -> ANSWER_GAME.
		{
			GlobalPacketType pc = make_packet(NET_QUERY_GAME, "whoever");
			GlobalPacketType pr = pc;
			bool c = Process_Global_Packet(&pc, &addr);
			bool r = cnc_netdlg_td_process_global_packet(&pr, &addr) != 0;
			check_eq((long)c, (long)r, "QUERY_GAME return agrees", index++);
			check(c, "QUERY_GAME answered true", index++);
			check_eq((long)NET_ANSWER_GAME, (long)Ipx.LastSent.Command, "C++ sent ANSWER_GAME", index++);
			check_eq((long)NET_ANSWER_GAME, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust sent ANSWER_GAME", index++);
			check_strong("AliceGame", Ipx.LastSent.Name, "C++ answer name", index++);
			cnc_netdlg_td_stub_ipx_last_sent_name(buf_r, sizeof(buf_r));
			check_strong("AliceGame", buf_r, "Rust answer name", index++);
			check_eq(0, (long)Ipx.LastSent.GameInfo.IsOpen, "C++ IsOpen mirrors NetOpen=0", index++);
			check_eq(0, (long)cnc_netdlg_td_stub_ipx_last_sent_gameinfo_isopen(), "Rust IsOpen mirrors NetOpen=0", index++);
			check_eq(2, (long)Ipx.LastSent.GameInfo.Version, "C++ version (PATCH v2)", index++);
			check_eq(2, (long)cnc_netdlg_td_stub_ipx_last_sent_gameinfo_version(), "Rust version (PATCH v2)", index++);
			check_eq(1, (long)Ipx.LastAck, "C++ ack required", index++);
			check_eq(1, (long)cnc_netdlg_td_stub_ipx_last_ack(), "Rust ack required", index++);
		}
		// QUERY_PLAYER for our game -> ANSWER_PLAYER.
		{
			GlobalPacketType pc = make_packet(NET_QUERY_PLAYER, "AliceGame");
			GlobalPacketType pr = pc;
			bool c = Process_Global_Packet(&pc, &addr);
			bool r = cnc_netdlg_td_process_global_packet(&pr, &addr) != 0;
			check_eq((long)c, (long)r, "QUERY_PLAYER return agrees", index++);
			check(c, "QUERY_PLAYER answered true", index++);
			check_eq((long)NET_ANSWER_PLAYER, (long)Ipx.LastSent.Command, "C++ sent ANSWER_PLAYER", index++);
			check_eq((long)NET_ANSWER_PLAYER, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust sent ANSWER_PLAYER", index++);
			check_strong("Alice", Ipx.LastSent.Name, "C++ player name", index++);
			cnc_netdlg_td_stub_ipx_last_sent_name(buf_r, sizeof(buf_r));
			check_strong("Alice", buf_r, "Rust player name", index++);
			check_eq((long)HOUSE_BAD, (long)Ipx.LastSent.PlayerInfo.House, "C++ player house", index++);
			check_eq((long)HOUSE_BAD, (long)cnc_netdlg_td_stub_ipx_last_sent_player_house(), "Rust player house", index++);
			check_eq(3, (long)Ipx.LastSent.PlayerInfo.Color, "C++ player color", index++);
			check_eq(3, (long)cnc_netdlg_td_stub_ipx_last_sent_player_color(), "Rust player color", index++);
			unsigned long expect_crc = Compute_Name_CRC((char *)"AliceGame");
			check_eq((long)expect_crc, (long)Ipx.LastSent.PlayerInfo.NameCRC, "C++ NameCRC", index++);
			check_eq((long)expect_crc, (long)cnc_netdlg_td_stub_ipx_last_sent_player_namecrc(), "Rust NameCRC", index++);
		}
		// Wrong game name -> false, no send.
		{
			int sends_c = Ipx.SendCalls;
			int sends_r = cnc_netdlg_td_stub_ipx_send_calls();
			GlobalPacketType pc = make_packet(NET_QUERY_PLAYER, "OtherGame");
			GlobalPacketType pr = pc;
			check_eq((long)Process_Global_Packet(&pc, &addr), (long)cnc_netdlg_td_process_global_packet(&pr, &addr), "wrong-game return agrees", index++);
			check_eq(sends_c, Ipx.SendCalls, "C++ did not send", index++);
			check_eq(sends_r, cnc_netdlg_td_stub_ipx_send_calls(), "Rust did not send", index++);
		}
		// Stealth mode -> false even for QUERY_GAME.
		{
			NetStealth = true;
			cnc_netdlg_td_stub_set_int(SI_NETSTEALTH, 1);
			GlobalPacketType pc = make_packet(NET_QUERY_GAME, "whoever");
			GlobalPacketType pr = pc;
			bool c = Process_Global_Packet(&pc, &addr);
			bool r = cnc_netdlg_td_process_global_packet(&pr, &addr) != 0;
			check_eq((long)c, (long)r, "stealth return agrees", index++);
			check(!c, "stealth QUERY_GAME unanswered", index++);
			NetStealth = false;
			cnc_netdlg_td_stub_set_int(SI_NETSTEALTH, 0);
		}
		// Unknown command -> false.
		{
			GlobalPacketType pc = make_packet(NET_PING, "whoever");
			GlobalPacketType pr = pc;
			check_eq((long)Process_Global_Packet(&pc, &addr), (long)cnc_netdlg_td_process_global_packet(&pr, &addr), "PING return agrees", index++);
		}
	}

	std::printf("==> Init_Network / Shutdown_Network\n");
	{
		reset_both();
		// IPX init failure.
		Ipx.InitResult = 0;
		cnc_netdlg_td_stub_set_int(SI_IPXINIT, 0);
		check_eq((long)Init_Network(), (long)cnc_netdlg_td_init_network(), "init-fail return agrees", index++);
		check(!Init_Network(), "init failure returns false (C++)", index++);
		check_eq(1, (long)(MetaPacket == NULL), "no MetaPacket on init failure (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_meta_is_null(), "no MetaPacket on init failure (Rust)", index++);
		// Success with bridge.
		reset_both();
		Ipx.InitResult = 1;
		IsBridge = 1;
		memset(&BridgeNet, 0, sizeof(BridgeNet));
		BridgeNet.NetworkNumber[0] = 1;
		BridgeNet.NetworkNumber[1] = 2;
		BridgeNet.NetworkNumber[2] = 3;
		BridgeNet.NetworkNumber[3] = 4;
		GameToPlay = GAME_IPX;
		cnc_netdlg_td_stub_set_int(SI_IPXINIT, 1);
		cnc_netdlg_td_stub_set_int(SI_ISBRIDGE, 1);
		cnc_netdlg_td_stub_set_int(SI_GAMETOPLAY, GAME_IPX);
		{
			unsigned char net[4] = {1, 2, 3, 4};
			unsigned char node[6] = {0};
			IPXAddressClass bn(net, node);
			// Rust side: set BridgeNet bytes through a throwaway packet push is
			// overkill; the bridge number reaches Set_Bridge only via
			// BridgeNet.Get_Address, so compare the recorded bridge bytes
			// after seeding both BridgeNets identically below.
			(void)bn;
		}
		bool c = Init_Network();
		bool r = cnc_netdlg_td_init_network() != 0;
		check_eq((long)c, (long)r, "init-ok return agrees", index++);
		check(c, "init success true", index++);
		check(MetaPacket != NULL, "MetaPacket allocated (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_meta_is_null(), "MetaPacket allocated (Rust)", index++);
		// Shutdown frees it and clears the game name.
		strcpy(MPlayerGameName, "SomeGame");
		cnc_netdlg_td_stub_set_mplayer_game_name("SomeGame");
		Shutdown_Network();
		cnc_netdlg_td_shutdown_network();
		check_eq(1, (long)(MetaPacket == NULL), "MetaPacket freed (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_meta_is_null(), "MetaPacket freed (Rust)", index++);
		check_eq(0, (long)MPlayerGameName[0], "game name cleared (C++)", index++);
		cnc_netdlg_td_stub_get_mplayer_game_name(buf_r, sizeof(buf_r));
		check_strong("", buf_r, "game name cleared (Rust)", index++);
	}

	std::printf("==> Destroy_Connection\n");
	{
		reset_both();
		MPlayerCount = 3;
		MPlayerID[0] = 10; MPlayerID[1] = 20; MPlayerID[2] = 30;
		MPlayerHouses[0] = HOUSE_GOOD; MPlayerHouses[1] = HOUSE_BAD; MPlayerHouses[2] = HOUSE_NEUTRAL;
		strcpy(MPlayerNames[0], "A"); strcpy(MPlayerNames[1], "B"); strcpy(MPlayerNames[2], "C");
		TheirProcessTime[0] = 100; TheirProcessTime[1] = 200; TheirProcessTime[2] = 300;
		HouseClass::As_Pointer(HOUSE_BAD)->IsHuman = true;
		HouseClass::As_Pointer(HOUSE_BAD)->IsStarted = false;
		cnc_netdlg_td_stub_set_int(SI_COUNT, 3);
		for (int i = 0; i < 3; i++) {
			cnc_netdlg_td_stub_set_mplayer_id(i, MPlayerID[i]);
			cnc_netdlg_td_stub_set_mplayer_house_arr(i, (int)MPlayerHouses[i]);
			cnc_netdlg_td_stub_set_mplayer_name_arr(i, MPlayerNames[i]);
			cnc_netdlg_td_stub_set_their_process_time(i, TheirProcessTime[i]);
		}
		cnc_netdlg_td_stub_set_house_flags(HOUSE_BAD, 1, 0);
		Destroy_Connection(20, 1);
		cnc_netdlg_td_destroy_connection(20, 1);
		check_eq(2, (long)MPlayerCount, "count decremented (C++)", index++);
		check_eq(2, (long)cnc_netdlg_td_stub_get_int(SI_COUNT), "count decremented (Rust)", index++);
		check_eq(30, (long)MPlayerID[1], "ids shifted (C++)", index++);
		check_eq(30, (long)cnc_netdlg_td_stub_get_mplayer_id(1), "ids shifted (Rust)", index++);
		check_eq((long)HOUSE_NEUTRAL, (long)MPlayerHouses[1], "houses shifted (C++)", index++);
		check_eq((long)HOUSE_NEUTRAL, (long)cnc_netdlg_td_stub_get_mplayer_house_arr(1), "houses shifted (Rust)", index++);
		check_strong("C", MPlayerNames[1], "names shifted (C++)", index++);
		cnc_netdlg_td_stub_get_mplayer_name_arr(1, buf_r, sizeof(buf_r));
		check_strong("C", buf_r, "names shifted (Rust)", index++);
		check_eq(300, (long)TheirProcessTime[1], "process times shifted (C++)", index++);
		check_eq(300, (long)cnc_netdlg_td_stub_get_their_process_time(1), "process times shifted (Rust)", index++);
		check_eq(0, (long)HouseClass::As_Pointer(HOUSE_BAD)->IsHuman, "house AI now (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_house_is_human(HOUSE_BAD), "house AI now (Rust)", index++);
		check_eq(1, (long)HouseClass::As_Pointer(HOUSE_BAD)->IsStarted, "house started (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_house_is_started(HOUSE_BAD), "house started (Rust)", index++);
		check_eq(1, (long)Ipx.DeleteCalls, "connection deleted (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_ipx_delete_calls(), "connection deleted (Rust)", index++);
		check_eq(20, (long)Ipx.LastDeleteID, "deleted id (C++)", index++);
		check_eq(20, (long)cnc_netdlg_td_stub_ipx_last_delete_id(), "deleted id (Rust)", index++);
		check_eq(1, (long)Messages.AddMessageCalls, "lost message added (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_messages_add_calls(), "lost message added (Rust)", index++);
		check_strong("Connection to CONN20 lost!", Messages.LastMessage, "lost message text (C++)", index++);
		cnc_netdlg_td_stub_messages_last_message(buf_r, sizeof(buf_r));
		check_strong("Connection to CONN20 lost!", buf_r, "lost message text (Rust)", index++);
		// error=2: no message, still deletes and decrements to 1 -> just-you message.
		// (id stays < 96: MPlayerID_To_ColorIndex(id) indexes the 6-entry
		// MPlayerTColors array, and ids >= 96 read out of bounds shipped.)
		Destroy_Connection(40, 2);
		cnc_netdlg_td_destroy_connection(40, 2);
		check_eq(1, (long)MPlayerCount, "count to one (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_get_int(SI_COUNT), "count to one (Rust)", index++);
		check_eq(2, (long)Messages.AddMessageCalls, "just-you message added (C++)", index++);
		check_eq(2, (long)cnc_netdlg_td_stub_messages_add_calls(), "just-you message added (Rust)", index++);
		cnc_netdlg_td_stub_messages_last_message(buf_r, sizeof(buf_r));
		check_strong(Messages.LastMessage, buf_r, "just-you text agrees", index++);
	}

	std::printf("==> Clear_Game_List / Clear_Player_List\n");
	{
		reset_both();
		ListClass list_c;
		list_c.Add_Item(dup_str("g1"));
		list_c.Add_Item(dup_str("g2"));
		{
			NodeNameType *who = new NodeNameType;
			strcpy(who->Name, "g1");
			Games.Add(who);
			who = new NodeNameType;
			strcpy(who->Name, "g2");
			Games.Add(who);
		}
		unsigned char net[4] = {1, 0, 0, 0};
		unsigned char node[6] = {0};
		cnc_netdlg_td_stub_add_game("g1", 1, 2, 100, net, node);
		cnc_netdlg_td_stub_add_game("g2", 0, 2, 200, net, node);
		ListClass list_r;
		list_r.Add_Item(dup_str("g1"));
		list_r.Add_Item(dup_str("g2"));
		Clear_Game_List(&list_c);
		cnc_netdlg_td_clear_game_list(&list_r);
		check_eq(0, (long)list_c.Count(), "game list cleared (C++)", index++);
		check_eq(0, (long)list_r.Count(), "game list cleared (Rust)", index++);
		check_eq(0, (long)Games.Count(), "Games cleared (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_games_count(), "Games cleared (Rust)", index++);
		// Player list.
		reset_both();
		ListClass plist_c;
		plist_c.Add_Item(dup_str("p1"));
		{
			NodeNameType *who = new NodeNameType;
			strcpy(who->Name, "p1");
			Players.Add(who);
		}
		cnc_netdlg_td_stub_add_player("p1", HOUSE_GOOD, 2, 5, net, node);
		ListClass plist_r;
		plist_r.Add_Item(dup_str("p1"));
		Clear_Player_List(&plist_c);
		cnc_netdlg_td_clear_player_list(&plist_r);
		check_eq(0, (long)plist_c.Count(), "player list cleared (C++)", index++);
		check_eq(0, (long)plist_r.Count(), "player list cleared (Rust)", index++);
		check_eq(0, (long)Players.Count(), "Players cleared (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_players_count(), "Players cleared (Rust)", index++);
	}

	std::printf("==> Request_To_Join\n");
	{
		struct Case { char const *name; int join_index; int isopen; unsigned long version; int isv107; int expect_rc; int expect_box; };
		Case cases[] = {
			{"Alice", 5, 1, 2, 0, 0, TXT_NOTHING_TO_JOIN},
			{"", 0, 1, 2, 0, 0, TXT_NAME_ERROR},
			{"Alice", 0, 0, 2, 0, 0, TXT_GAME_IS_CLOSED},
			{"Alice", 0, 1, 1, 0, 0, TXT_DESTGAME_OUTDATED},
			{"Alice", 0, 1, 3, 0, 0, TXT_YOURGAME_OUTDATED},
			{"Alice", 0, 1, 1, 1, 1, 0},
		};
		unsigned char net[4] = {7, 0, 0, 0};
		unsigned char node[6] = {3};
		for (Case &tc : cases) {
			reset_both();
			{
				NodeNameType *who = new NodeNameType;
				strcpy(who->Name, "Game1");
				who->Game.IsOpen = (unsigned char)tc.isopen;
				who->Game.Version = tc.version;
				who->Address.NetworkNumber[0] = 7;
				who->Address.NodeAddress[0] = 3;
				Games.Add(who);
			}
			cnc_netdlg_td_stub_add_game("Game1", tc.isopen, tc.version, 0, net, node);
			cnc_netdlg_td_stub_set_int(SI_ISV107, tc.isv107);
			IsV107 = tc.isv107 != 0;
			ListClass plist_c;
			ListClass plist_r;
			char name_c[32];
			char name_r[32];
			strcpy(name_c, tc.name);
			strcpy(name_r, tc.name);
			int rc_c = Request_To_Join(name_c, tc.join_index, &plist_c, HOUSE_BAD, 4);
			int rc_r = cnc_netdlg_td_request_to_join(name_r, tc.join_index, &plist_r, HOUSE_BAD, 4);
			check_eq(rc_c, rc_r, "Request_To_Join return agrees", index++);
			check_eq(tc.expect_rc, rc_c, "Request_To_Join expected return", index++);
			if (tc.expect_box) {
				check_eq(tc.expect_box, (int)Stub_LastMessageBoxText, "C++ messagebox text", index++);
				check_eq(tc.expect_box, (int)cnc_netdlg_td_stub_messagebox_last_text(), "Rust messagebox text", index++);
				check_eq(1, (long)Stub_MessageBoxCalls, "C++ one messagebox", index++);
				check_eq(1, (long)cnc_netdlg_td_stub_messagebox_calls(), "Rust one messagebox", index++);
			} else {
				check_eq((long)NET_QUERY_JOIN, (long)Ipx.LastSent.Command, "C++ join packet", index++);
				check_eq((long)NET_QUERY_JOIN, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust join packet", index++);
				check_strong("Alice", MPlayerName, "C++ saved name", index++);
				cnc_netdlg_td_stub_get_mplayer_name(buf_r, sizeof(buf_r));
				check_strong("Alice", buf_r, "Rust saved name", index++);
				check_eq(1, (long)Ipx.LastAck, "C++ join ack", index++);
				check_eq(1, (long)cnc_netdlg_td_stub_ipx_last_ack(), "Rust join ack", index++);
				check_eq((long)HOUSE_BAD, (long)Ipx.LastSent.PlayerInfo.House, "C++ join house", index++);
				check_eq((long)HOUSE_BAD, (long)cnc_netdlg_td_stub_ipx_last_sent_player_house(), "Rust join house", index++);
				check_eq(4, (long)Ipx.LastSent.PlayerInfo.Color, "C++ join color", index++);
				check_eq(4, (long)cnc_netdlg_td_stub_ipx_last_sent_player_color(), "Rust join color", index++);
			}
		}
		// Duplicate player name (case-insensitive).
		reset_both();
		{
			NodeNameType *who = new NodeNameType;
			strcpy(who->Name, "Game1");
			who->Game.IsOpen = 1;
			who->Game.Version = 2;
			Games.Add(who);
			who = new NodeNameType;
			strcpy(who->Name, "Bob");
			Players.Add(who);
		}
		cnc_netdlg_td_stub_add_game("Game1", 1, 2, 0, net, node);
		cnc_netdlg_td_stub_add_player("Bob", HOUSE_GOOD, 0, 0, net, node);
		{
			ListClass plist_c;
			ListClass plist_r;
			char name_c[] = "bob";
			char name_r[] = "bob";
			int rc_c = Request_To_Join(name_c, 0, &plist_c, HOUSE_GOOD, 0);
			int rc_r = cnc_netdlg_td_request_to_join(name_r, 0, &plist_r, HOUSE_GOOD, 0);
			check_eq(rc_c, rc_r, "duplicate-name return agrees", index++);
			check_eq(0, rc_c, "duplicate name rejected", index++);
			check_eq(TXT_NAME_MUSTBE_UNIQUE, (int)Stub_LastMessageBoxText, "C++ unique message", index++);
			check_eq(TXT_NAME_MUSTBE_UNIQUE, (int)cnc_netdlg_td_stub_messagebox_last_text(), "Rust unique message", index++);
		}
	}

	std::printf("==> Send_Join_Queries\n");
	{
		reset_both();
		unsigned char net[4] = {1, 0, 0, 0};
		unsigned char node[6] = {0};
		Stub_SetTick(1000);
		cnc_netdlg_td_stub_set_tick(1000);
		{
			NodeNameType *who = new NodeNameType;
			strcpy(who->Name, "Game1");
			Games.Add(who);
		}
		cnc_netdlg_td_stub_add_game("Game1", 1, 2, 0, net, node);
		Send_Join_Queries(-1, 1, 0);
		cnc_netdlg_td_send_join_queries(-1, 1, 0);
		check_eq(1, (long)Ipx.SendCalls, "game query sent (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_ipx_send_calls(), "game query sent (Rust)", index++);
		check_eq((long)NET_QUERY_GAME, (long)Ipx.LastSent.Command, "C++ query game cmd", index++);
		check_eq((long)NET_QUERY_GAME, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust query game cmd", index++);
		// Immediate repeat inside the 120-tick window: no resend.
		Send_Join_Queries(-1, 0, 0);
		cnc_netdlg_td_send_join_queries(-1, 0, 0);
		check_eq(1, (long)Ipx.SendCalls, "no resend in window (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_ipx_send_calls(), "no resend in window (Rust)", index++);
		// Past the window: resend.
		Stub_SetTick(1121);
		cnc_netdlg_td_stub_set_tick(1121);
		Send_Join_Queries(-1, 0, 0);
		cnc_netdlg_td_send_join_queries(-1, 0, 0);
		check_eq(2, (long)Ipx.SendCalls, "resend after window (C++)", index++);
		check_eq(2, (long)cnc_netdlg_td_stub_ipx_send_calls(), "resend after window (Rust)", index++);
		// Player query now.
		Send_Join_Queries(0, 0, 1);
		cnc_netdlg_td_send_join_queries(0, 0, 1);
		check_eq((long)NET_QUERY_PLAYER, (long)Ipx.LastSent.Command, "C++ query player cmd", index++);
		check_eq((long)NET_QUERY_PLAYER, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust query player cmd", index++);
		check_strong("Game1", Ipx.LastSent.Name, "C++ player query name", index++);
		cnc_netdlg_td_stub_ipx_last_sent_name(buf_r, sizeof(buf_r));
		check_strong("Game1", buf_r, "Rust player query name", index++);
		// Bridged: game query goes out twice.
		reset_both();
		Stub_SetTick(5000);
		cnc_netdlg_td_stub_set_tick(5000);
		IsBridge = 1;
		cnc_netdlg_td_stub_set_int(SI_ISBRIDGE, 1);
		Send_Join_Queries(-1, 1, 0);
		cnc_netdlg_td_send_join_queries(-1, 1, 0);
		check_eq(2, (long)Ipx.SendCalls, "bridged double send (C++)", index++);
		check_eq(2, (long)cnc_netdlg_td_stub_ipx_send_calls(), "bridged double send (Rust)", index++);
	}

	std::printf("==> Get_Join_Responses\n");
	{
		reset_both();
		Stub_SetTick(500);
		cnc_netdlg_td_stub_set_tick(500);
		strcpy(MPlayerName, "Alice");
		cnc_netdlg_td_stub_set_mplayer_name("Alice");
		ListClass gamelist_c;
		ColorListClass playerlist_c;
		ListClass gamelist_r;
		ColorListClass playerlist_r;
		int joinstate_c = JOIN_NOTHING;
		int joinstate_r = JOIN_NOTHING;
		IPXAddressClass addr = make_addr(9, 7);
		// Empty queue.
		check_eq((long)EV_NONE, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, -1), "empty queue EV_NONE (C++)", index++);
		check_eq((long)EV_NONE, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, -1), "empty queue EV_NONE (Rust)", index++);
		// ANSWER_GAME (open): new game.
		{
			GlobalPacketType p = make_packet(NET_ANSWER_GAME, "GameOne");
			p.GameInfo.IsOpen = 1;
			p.GameInfo.Version = 2;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_NEW_GAME, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, -1), "new game event (C++)", index++);
		check_eq((long)EV_NEW_GAME, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, -1), "new game event (Rust)", index++);
		check_eq(1, (long)Games.Count(), "one game (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_games_count(), "one game (Rust)", index++);
		check_eq(1, (long)gamelist_c.Count(), "gamelist one (C++)", index++);
		check_eq(1, (long)gamelist_r.Count(), "gamelist one (Rust)", index++);
		check_strong("GameOne's Game", gamelist_c.Get_Item(0), "gamelist text (C++)", index++);
		check_strong("GameOne's Game", gamelist_r.Get_Item(0), "gamelist text (Rust)", index++);
		check_eq(1, (long)Games[0]->Game.IsOpen, "game open (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_game_isopen(0), "game open (Rust)", index++);
		check_eq(2, (long)Games[0]->Game.Version, "game version (C++)", index++);
		check_eq(2, (long)cnc_netdlg_td_stub_game_version(0), "game version (Rust)", index++);
		check_eq(500, (long)Games[0]->Game.LastTime, "game lasttime (C++)", index++);
		check_eq(500, (long)cnc_netdlg_td_stub_game_lasttime(0), "game lasttime (Rust)", index++);
		// ANSWER_PLAYER for the selected game.
		{
			GlobalPacketType p = make_packet(NET_ANSWER_PLAYER, "Bob");
			p.PlayerInfo.House = HOUSE_GOOD;
			p.PlayerInfo.Color = 2;
			p.PlayerInfo.NameCRC = Compute_Name_CRC((char *)"GameOne");
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_NEW_PLAYER, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, 0), "new player event (C++)", index++);
		check_eq((long)EV_NEW_PLAYER, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, 0), "new player event (Rust)", index++);
		check_eq(1, (long)Players.Count(), "one player (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_players_count(), "one player (Rust)", index++);
		check_strong("Bob\tGDI", playerlist_c.Get_Item(0), "playerlist text (C++)", index++);
		check_strong("Bob\tGDI", playerlist_r.Get_Item(0), "playerlist text (Rust)", index++);
		check_eq((long)MPlayerTColors[2], (long)playerlist_c.Colors[0], "player color (C++)", index++);
		check_eq((long)MPlayerTColors[2], (long)playerlist_r.Colors[0], "player color (Rust)", index++);
		// CONFIRM_JOIN.
		{
			GlobalPacketType p = make_packet(NET_CONFIRM_JOIN, "GameOne");
			p.PlayerInfo.House = HOUSE_BAD;
			p.PlayerInfo.Color = 5;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_STATE_CHANGE, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, 0), "confirm event (C++)", index++);
		check_eq((long)EV_STATE_CHANGE, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, 0), "confirm event (Rust)", index++);
		check_eq((long)JOIN_CONFIRMED, (long)joinstate_c, "confirmed state (C++)", index++);
		check_eq((long)JOIN_CONFIRMED, (long)joinstate_r, "confirmed state (Rust)", index++);
		check_strong("GameOne", MPlayerGameName, "game name set (C++)", index++);
		cnc_netdlg_td_stub_get_mplayer_game_name(buf_r, sizeof(buf_r));
		check_strong("GameOne", buf_r, "game name set (Rust)", index++);
		// GAME_OPTIONS while confirmed.
		cnc_netdlg_td_stub_scenario_add("scen1.ini", 77);
		cnc_netdlg_td_stub_scenario_add("scen2.ini", 88);
		{
			NodeNameType *who = new NodeNameType;
			// (scenario names on the C++ side)
			(void)who;
		}
		{
			char *s1 = dup_str("scen1.ini");
			char *s2 = dup_str("scen2.ini");
			MPlayerScenarios.Add(s1);
			MPlayerScenarios.Add(s2);
			MPlayerFilenum.Add(77);
			MPlayerFilenum.Add(88);
		}
		{
			GlobalPacketType p = make_packet(NET_GAME_OPTIONS, "GameOne");
			p.ScenarioInfo.Credits = 7000;
			p.ScenarioInfo.IsBases = 1;
			p.ScenarioInfo.IsTiberium = 1;
			p.ScenarioInfo.IsGoodies = 0;
			p.ScenarioInfo.IsGhosties = 1;
			p.ScenarioInfo.BuildLevel = 5;
			p.ScenarioInfo.UnitCount = 42;
			p.ScenarioInfo.Seed = 1234;
			p.ScenarioInfo.GameSpeed = 9;
			p.ScenarioInfo.Scenario = 88;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_GAME_OPTIONS, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, 0), "options event (C++)", index++);
		check_eq((long)EV_GAME_OPTIONS, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, 0), "options event (Rust)", index++);
		check_eq(7000, (long)MPlayerCredits, "credits (C++)", index++);
		check_eq(7000, (long)cnc_netdlg_td_stub_get_int(SI_CREDITS), "credits (Rust)", index++);
		check_eq(1, (long)ScenarioIdx, "scenario idx (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_get_int(SI_SCENARIOIDX), "scenario idx (Rust)", index++);
		check_eq(1234, (long)Seed, "seed (C++)", index++);
		check_eq(1234, (long)cnc_netdlg_td_stub_get_int(SI_SEED), "seed (Rust)", index++);
		check_eq(1, (long)Special.IsTGrowth, "tgrowth on (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_get_int(SI_SPECIAL_TGROWTH), "tgrowth on (Rust)", index++);
		// NET_GO.
		{
			GlobalPacketType p = make_packet(NET_GO, "GameOne");
			p.ResponseTime.OneWay = 33;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_STATE_CHANGE, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, 0), "go event (C++)", index++);
		check_eq((long)EV_STATE_CHANGE, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, 0), "go event (Rust)", index++);
		check_eq(33, (long)MPlayerMaxAhead, "max ahead (C++)", index++);
		check_eq(33, (long)cnc_netdlg_td_stub_get_u64(0), "max ahead (Rust)", index++);
		check_eq((long)JOIN_GAME_START, (long)joinstate_c, "game start state (C++)", index++);
		check_eq((long)JOIN_GAME_START, (long)joinstate_r, "game start state (Rust)", index++);
		// SIGN_OFF from Bob's address removes the player.
		{
			GlobalPacketType p = make_packet(NET_SIGN_OFF, "Bob");
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_PLAYER_SIGNOFF, (long)Get_Join_Responses((JoinStateType *)&joinstate_c, &gamelist_c, &playerlist_c, 0), "signoff event (C++)", index++);
		check_eq((long)EV_PLAYER_SIGNOFF, (long)cnc_netdlg_td_get_join_responses(&joinstate_r, &gamelist_r, &playerlist_r, 0), "signoff event (Rust)", index++);
		check_eq(0, (long)Players.Count(), "player removed (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_players_count(), "player removed (Rust)", index++);
	}

	std::printf("==> Get_NewGame_Responses\n");
	{
		reset_both();
		strcpy(MPlayerName, "Host");
		cnc_netdlg_td_stub_set_mplayer_name("Host");
		ColorListClass playerlist_c;
		ColorListClass playerlist_r;
		IPXAddressClass addr = make_addr(4, 2);
		// QUERY_JOIN from Carol, color 3 free.
		{
			GlobalPacketType p = make_packet(NET_QUERY_JOIN, "Carol");
			p.PlayerInfo.House = HOUSE_GOOD;
			p.PlayerInfo.Color = 3;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
		}
		check_eq((long)EV_NEW_PLAYER, (long)Get_NewGame_Responses(&playerlist_c), "join request event (C++)", index++);
		check_eq((long)EV_NEW_PLAYER, (long)cnc_netdlg_td_get_newgame_responses(&playerlist_r), "join request event (Rust)", index++);
		check_eq(1, (long)Players.Count(), "carol added (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_players_count(), "carol added (Rust)", index++);
		check_eq(3, (long)Players[0]->Player.Color, "carol color (C++)", index++);
		check_eq(3, (long)cnc_netdlg_td_stub_player_color(0), "carol color (Rust)", index++);
		check_eq((long)NET_CONFIRM_JOIN, (long)Ipx.LastSent.Command, "C++ confirm sent", index++);
		check_eq((long)NET_CONFIRM_JOIN, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust confirm sent", index++);
		check_eq(1, (long)Ipx.LastAck, "C++ confirm ack", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_ipx_last_ack(), "Rust confirm ack", index++);
		check_strong("Carol\tGDI", playerlist_c.Get_Item(0), "carol list text (C++)", index++);
		check_strong("Carol\tGDI", playerlist_r.Get_Item(0), "carol list text (Rust)", index++);
		// Resend from same name+address: ignored, no new send.
		{
			int sends_c = Ipx.SendCalls;
			int sends_r = cnc_netdlg_td_stub_ipx_send_calls();
			GlobalPacketType p = make_packet(NET_QUERY_JOIN, "Carol");
			p.PlayerInfo.House = HOUSE_GOOD;
			p.PlayerInfo.Color = 3;
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
			check_eq((long)EV_NONE, (long)Get_NewGame_Responses(&playerlist_c), "resend ignored (C++)", index++);
			check_eq((long)EV_NONE, (long)cnc_netdlg_td_get_newgame_responses(&playerlist_r), "resend ignored (Rust)", index++);
			check_eq(sends_c, (long)Ipx.SendCalls, "no resend packet (C++)", index++);
			check_eq(sends_r, (long)cnc_netdlg_td_stub_ipx_send_calls(), "no resend packet (Rust)", index++);
			check_eq(1, (long)Players.Count(), "still one carol (C++)", index++);
		}
		// Same name, different address: reject.
		{
			IPXAddressClass addr2 = make_addr(8, 8);
			GlobalPacketType p = make_packet(NET_QUERY_JOIN, "Carol");
			p.PlayerInfo.House = HOUSE_GOOD;
			p.PlayerInfo.Color = 1;
			Stub_PushGlobalPacket(p, addr2);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr2);
			check_eq((long)EV_NONE, (long)Get_NewGame_Responses(&playerlist_c), "dupe rejected event (C++)", index++);
			check_eq((long)EV_NONE, (long)cnc_netdlg_td_get_newgame_responses(&playerlist_r), "dupe rejected event (Rust)", index++);
			check_eq((long)NET_REJECT_JOIN, (long)Ipx.LastSent.Command, "C++ reject sent", index++);
			check_eq((long)NET_REJECT_JOIN, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust reject sent", index++);
		}
		// Carol signs off.
		{
			GlobalPacketType p = make_packet(NET_SIGN_OFF, "Carol");
			Stub_PushGlobalPacket(p, addr);
			cnc_netdlg_td_stub_push_global_packet(&p, &addr);
			Get_NewGame_Responses(&playerlist_c);
			cnc_netdlg_td_get_newgame_responses(&playerlist_r);
		}
		check_eq(0, (long)Players.Count(), "carol removed (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_players_count(), "carol removed (Rust)", index++);
		check_eq(0, (long)ColorUsed[3], "color freed (C++)", index++);
	}

	std::printf("==> Net_Reconnect_Dialog\n");
	{
		reset_both();
		Net_Reconnect_Dialog(0, 1, 0, 9);
		cnc_netdlg_td_net_reconnect_dialog(0, 1, 0, 9);
		check_eq((long)Stub_TextPrintCalls, (long)cnc_netdlg_td_stub_print_calls(), "fresh prints agree", index++);
		check_eq(4, (long)Stub_TextPrintCalls, "fresh prints four (C++)", index++);
		cnc_netdlg_td_stub_print_last_text(buf_r, sizeof(buf_r));
		check_strong(Stub_LastPrintText, buf_r, "last print text agrees", index++);
		check_eq(1, (long)Stub_DialogBoxCalls, "dialog box drawn (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_dialogbox_calls(), "dialog box drawn (Rust)", index++);
		// Update-only path prints the countdown again.
		int before_c = Stub_TextPrintCalls;
		int before_r = cnc_netdlg_td_stub_print_calls();
		Net_Reconnect_Dialog(0, 0, 0, 4);
		cnc_netdlg_td_net_reconnect_dialog(0, 0, 0, 4);
		check_eq(1, (long)(Stub_TextPrintCalls - before_c), "update prints once (C++)", index++);
		check_eq(1, (long)(cnc_netdlg_td_stub_print_calls() - before_r), "update prints once (Rust)", index++);
	}

	std::printf("==> Wait_For_Focus\n");
	{
		reset_both();
		GameInFocus = true;
		cnc_netdlg_td_stub_set_int(SI_FOCUS, 1);
		Wait_For_Focus();
		cnc_netdlg_td_wait_for_focus();
		check_eq(1, (long)Stub_ShowWindowCalls, "show window once (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_showwindow_calls(), "show window once (Rust)", index++);
		check_eq(0, (long)Stub_DebugStringCalls, "no waiting debug (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_debug_calls(), "no waiting debug (Rust)", index++);
		// Out of focus for three checks, then focus arrives.
		reset_both();
		GameInFocus = false;
		cnc_netdlg_td_stub_set_int(SI_FOCUS, 0);
		AllSurfaces.SurfacesRestored = TRUE;
		cnc_netdlg_td_stub_set_int(SI_SURFACES, 1);
		Stub_SetFocusAfterChecks(3);
		cnc_netdlg_td_stub_set_focus_after(3);
		Wait_For_Focus();
		cnc_netdlg_td_wait_for_focus();
		check_eq((long)Stub_FocusChecks, (long)cnc_netdlg_td_stub_focus_checks(), "focus checks agree", index++);
		check_eq(3, (long)Stub_FocusChecks, "three checks (C++)", index++);
		check_eq(0, (long)AllSurfaces.SurfacesRestored, "surfaces flagged (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_get_int(SI_SURFACES), "surfaces flagged (Rust)", index++);
	}

	std::printf("==> Remote_Connect (Join dialog cancel)\n");
	{
		reset_both();
		strcpy(MPlayerName, "Alice");
		cnc_netdlg_td_stub_set_mplayer_name("Alice");
		NetStealth = true;
		cnc_netdlg_td_stub_set_int(SI_NETSTEALTH, 1);
		Ipx.ResponseTimeScript = 10;
		cnc_netdlg_td_stub_set_u64(1, 10);
		Stub_PushKey(KN_ESC);
		cnc_netdlg_td_stub_push_key(KN_ESC);
		bool c = Remote_Connect();
		bool r = cnc_netdlg_td_remote_connect() != 0;
		check_eq((long)c, (long)r, "remote cancel return agrees", index++);
		check(!c, "remote cancel false", index++);
		// Exit-path Set_Timing(Response+2, -1, Response*4) overwrites the
		// entry (30,-1,600): with Response=10 both sides end at (12,-1,40).
		check_eq(12, (long)Ipx.TimingRetry, "retry timing (C++)", index++);
		check_eq(12, (long)cnc_netdlg_td_stub_ipx_timing_retry(), "retry timing (Rust)", index++);
		check_eq(-1, (long)Ipx.TimingMaxRetries, "max retries timing (C++)", index++);
		check_eq(-1, (long)cnc_netdlg_td_stub_ipx_timing_max_retries(), "max retries timing (Rust)", index++);
		check_eq(40, (long)Ipx.TimingTimeout, "timeout timing (C++)", index++);
		check_eq(40, (long)cnc_netdlg_td_stub_ipx_timing_timeout(), "timeout timing (Rust)", index++);
		check_eq(1, (long)Stub_ReadSettingsCalls, "settings read (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_read_settings_calls(), "settings read (Rust)", index++);
		check_eq(0, (long)Stub_WriteSettingsCalls, "no settings write on cancel (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_write_settings_calls(), "no settings write on cancel (Rust)", index++);
		check_eq((long)NetStealth, (long)cnc_netdlg_td_stub_get_int(SI_NETSTEALTH), "stealth restored agrees", index++);
		check_eq(1, (long)NetStealth, "stealth restored true", index++);
		check_eq(0, (long)NetOpen, "net closed (C++)", index++);
		check_eq(0, (long)cnc_netdlg_td_stub_get_int(SI_NETOPEN), "net closed (Rust)", index++);
		check_eq((long)Ipx.SendCalls, (long)cnc_netdlg_td_stub_ipx_send_calls(), "send counts agree", index++);
		check_eq((long)Ipx.LastSent.Command, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "last sent agrees", index++);
	}

	std::printf("==> Net_Join_Dialog (New path)\n");
	{
		reset_both();
		strcpy(MPlayerName, "Alice");
		cnc_netdlg_td_stub_set_mplayer_name("Alice");
		Stub_PushKey(107 | KN_BUTTON); // BUTTON_NEW | KN_BUTTON
		cnc_netdlg_td_stub_push_key(107 | KN_BUTTON);
		int c = Net_Join_Dialog();
		int r = cnc_netdlg_td_net_join_dialog();
		check_eq(c, r, "join-new return agrees", index++);
		check_eq(1, c, "join-new returns 1", index++);
	}

	std::printf("==> Net_New_Dialog (cancel)\n");
	{
		reset_both();
		strcpy(MPlayerName, "Host");
		cnc_netdlg_td_stub_set_mplayer_name("Host");
		MPlayerScenarios.Add(dup_str("scen1.ini"));
		MPlayerFilenum.Add(77);
		cnc_netdlg_td_stub_scenario_add("scen1.ini", 77);
		Stub_PushKey(111 | KN_BUTTON); // BUTTON_CANCEL | KN_BUTTON
		cnc_netdlg_td_stub_push_key(111 | KN_BUTTON);
		int c = Net_New_Dialog();
		int r = cnc_netdlg_td_net_new_dialog();
		check_eq(c, r, "new-cancel return agrees", index++);
		check_eq(0, c, "new-cancel returns 0", index++);
		check_eq((long)Ipx.SendCalls, (long)cnc_netdlg_td_stub_ipx_send_calls(), "new-cancel sends agree", index++);
		check_eq((long)NET_SIGN_OFF, (long)Ipx.LastSent.Command, "C++ signoff sent", index++);
		check_eq((long)NET_SIGN_OFF, (long)cnc_netdlg_td_stub_ipx_last_sent_command(), "Rust signoff sent", index++);
	}

	std::printf("==> Server_Remote_Connect (Fake New cancel)\n");
	{
		reset_both();
		strcpy(MPlayerName, "Host");
		cnc_netdlg_td_stub_set_mplayer_name("Host");
		MPlayerScenarios.Add(dup_str("scen1.ini"));
		MPlayerFilenum.Add(77);
		cnc_netdlg_td_stub_scenario_add("scen1.ini", 77);
		Stub_PushKey(100 | KN_BUTTON); // BUTTON_CANCEL | KN_BUTTON
		cnc_netdlg_td_stub_push_key(100 | KN_BUTTON);
		bool c = Server_Remote_Connect();
		bool r = cnc_netdlg_td_server_remote_connect() != 0;
		check_eq((long)c, (long)r, "server cancel return agrees", index++);
		check(!c, "server cancel false", index++);
		check_eq(1, (long)Stub_ReadSettingsCalls, "server read settings (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_read_settings_calls(), "server read settings (Rust)", index++);
		check_eq((long)Stub_WriteSettingsCalls, (long)cnc_netdlg_td_stub_write_settings_calls(), "server write settings agree", index++);
	}

	std::printf("==> Client_Remote_Connect (Fake Join cancel)\n");
	{
		reset_both();
		strcpy(MPlayerName, "Alice");
		cnc_netdlg_td_stub_set_mplayer_name("Alice");
		Stub_PushKey(100 | KN_BUTTON); // BUTTON_CANCEL | KN_BUTTON
		cnc_netdlg_td_stub_push_key(100 | KN_BUTTON);
		bool c = Client_Remote_Connect();
		bool r = cnc_netdlg_td_client_remote_connect() != 0;
		check_eq((long)c, (long)r, "client cancel return agrees", index++);
		check(!c, "client cancel false", index++);
		check_eq(1, (long)Stub_ReadSettingsCalls, "client read settings (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_read_settings_calls(), "client read settings (Rust)", index++);
		check_eq(1, (long)Stub_WriteSettingsCalls, "client write settings (C++)", index++);
		check_eq(1, (long)cnc_netdlg_td_stub_write_settings_calls(), "client write settings (Rust)", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAIL" : "PASS", checks, failures);
	return failures ? 1 : 0;
}
