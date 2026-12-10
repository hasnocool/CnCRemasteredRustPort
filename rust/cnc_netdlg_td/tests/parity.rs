//! Parity vs shipped `TIBERIANDAWN/NETDLG.CPP` values.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/netdlg_td_diff.cpp`, 282 checks), which drives the
//! original C++ and this translation over the same calls and compares
//! the results. The TD unit is live (2733 own live lines, measured
//! `--defines shipped`), unlike the Red Alert twin's six stubs.

use cnc_netdlg_td::*;
use std::ffi::{c_char, CString};

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn fill_name(dst: &mut [c_char; 12], s: &str) {
    for b in dst.iter_mut() {
        *b = 0;
    }
    for (i, b) in s.bytes().enumerate() {
        if i < 11 {
            dst[i] = b as c_char;
        }
    }
}

fn crc_of(s: &str) -> u32 {
    let c = cstr(s);
    unsafe { compute_name_crc(c.as_ptr() as *mut c_char) }
}

#[test]
fn crc_shipped_values() {
    let _g = lock();
    stub_reset();
    assert_eq!(crc_of(""), 0);
    assert_eq!(crc_of("A"), 65);
    assert_eq!(crc_of("abc"), 459);
    assert_eq!(crc_of("GameName"), 17923);
    assert_eq!(crc_of("MixedCASE123"), 312467);
    assert_eq!(crc_of("AliceGame"), 35339);
    assert_eq!(crc_of("GameOne"), 8949);
    // Compute_Name_CRC uppercases its copy (QUEUE.CPP Add_CRC walk).
    assert_eq!(crc_of("ABC"), crc_of("abc"));
    assert_eq!(crc_of("aBc"), crc_of("ABC"));
}

#[test]
fn crc_win32_wrap_vectors() {
    let _g = lock();
    stub_reset();
    // Independent Win32 algorithm: `unsigned long` is 32-bit, the
    // byte conversion is `(unsigned long)(signed char)` --
    // sign-extended, then truncated to 32 bits -- and the
    // shift/add wrap at 32 bits. `strupr` uppercases a-z first.
    fn win32_crc(bytes: &[u8]) -> u32 {
        let mut crc: u32 = 0;
        for &b in bytes {
            let b = if (97..=122).contains(&b) { b - 32 } else { b };
            let hibit: u32 = if crc & 0x8000_0000 != 0 { 1 } else { 0 };
            crc = crc
                .wrapping_mul(2)
                .wrapping_add(b as i8 as u32)
                .wrapping_add(hibit);
        }
        crc
    }
    fn crc_bytes(bytes: &[u8]) -> u32 {
        let c = CString::new(bytes).unwrap();
        unsafe { compute_name_crc(c.as_ptr() as *mut c_char) }
    }
    // Long ASCII name: a 64-bit walk diverges from Win32 here.
    let a30 = [b'A'; 30];
    assert_eq!(win32_crc(&a30), 1_073_741_775);
    assert_eq!(crc_bytes(&a30), win32_crc(&a30));
    // Bytes at/above 0x80 sign-extend through the char conversion.
    let high = [0xE9u8, b'a', 0x80, 0xFF];
    assert_eq!(win32_crc(&high), 4_294_967_120);
    assert_eq!(crc_bytes(&high), win32_crc(&high));
    // The harness 74-char sweep string, uppercased by strupr.
    let mixed = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ab";
    assert_eq!(win32_crc(mixed), 4_292_041_111);
    assert_eq!(crc_bytes(mixed), win32_crc(mixed));
}

#[test]
fn protocol_constants_and_sizes() {
    let _g = lock();
    stub_reset();
    // SESSION.H NetCommandType order.
    assert_eq!(NetCommandType_NET_QUERY_GAME, 0);
    assert_eq!(NetCommandType_NET_ANSWER_GAME, 1);
    assert_eq!(NetCommandType_NET_QUERY_PLAYER, 2);
    assert_eq!(NetCommandType_NET_ANSWER_PLAYER, 3);
    assert_eq!(NetCommandType_NET_QUERY_JOIN, 6);
    assert_eq!(NetCommandType_NET_CONFIRM_JOIN, 7);
    assert_eq!(NetCommandType_NET_REJECT_JOIN, 8);
    assert_eq!(NetCommandType_NET_GAME_OPTIONS, 9);
    assert_eq!(NetCommandType_NET_SIGN_OFF, 10);
    assert_eq!(NetCommandType_NET_GO, 11);
    assert_eq!(NetCommandType_NET_MESSAGE, 12);
    assert_eq!(NetCommandType_NET_PING, 13);
    // IPXGCONN.H product id every global packet must carry.
    assert_eq!(anon_84_COMMAND_AND_CONQUER, 0xAA01);
    // HousesType TD order.
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    // GlobalPacketType: Command + Name + the shipped union overlay
    // sized by its largest member (ScenarioInfo, 56 bytes) = 72
    // bytes on this ABI, harness-verified.
    assert_eq!(std::mem::size_of::<GlobalPacketType>(), 72);
    assert_eq!(std::mem::size_of::<IPXAddressClass>(), 10);
    // NodeNameType (SESSION.H:230): Name + Address + the union
    // overlay sized by Game (IsOpen + LastTime + Version = 24
    // bytes on this ABI) = 48 bytes, harness-verified. Game,
    // Player and Chat all start at the union offset.
    assert_eq!(std::mem::size_of::<NodeNameType>(), 48);
    assert_eq!(std::mem::offset_of!(NodeNameType, Address), 12);
    assert_eq!(std::mem::offset_of!(NodeNameType, U), 24);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Game), 24);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Game.LastTime), 32);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Game.Version), 40);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Player), 24);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Player.Color), 25);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Chat), 24);
    assert_eq!(std::mem::offset_of!(NodeNameType, U.Chat.LastChance), 32);
    // Overlay: Player.House and Game.IsOpen share offset 0.
    let mut node = NodeNameType::default();
    unsafe {
        node.U.Player.House = HousesType_HOUSE_BAD;
        assert_eq!(node.U.Game.IsOpen, HousesType_HOUSE_BAD as u8);
    }
}

#[test]
fn process_global_packet_answers_queries() {
    let _g = lock();
    stub_reset();
    stub_set_mplayer_name(cstr("Alice").as_ptr());
    stub_set_mplayer_game_name(cstr("AliceGame").as_ptr());
    stub_set_int(3, HousesType_HOUSE_BAD as i32);
    stub_set_int(1, 3);
    stub_set_int(17, 0); // NetOpen = false: QUERY_GAME answered
    stub_set_int(18, 0); // NetStealth off
    stub_set_int(21, 0); // PATCH branch, not v1.07
    let mut addr = IPXAddressClass::default();
    addr.NetworkNumber[0] = 9;
    addr.NodeAddress[0] = 7;
    // QUERY_GAME -> ANSWER_GAME with the game name, open mirrors NetOpen.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_QUERY_GAME,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "whoever");
    assert!(unsafe { process_global_packet(&mut pkt, &mut addr) });
    unsafe {
        let sent = &Ipx_29_get().LastSent;
        assert_eq!(sent.Command, NetCommandType_NET_ANSWER_GAME);
        assert_eq!(sent.U.GameInfo.IsOpen, 0);
        assert_eq!(sent.U.GameInfo.Version, 2); // PATCH: non-v107 version 2
        assert_eq!(Ipx_29_get().LastAck, 1);
    }
    // QUERY_PLAYER for our game -> ANSWER_PLAYER with shipped CRC.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_QUERY_PLAYER,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "AliceGame");
    assert!(unsafe { process_global_packet(&mut pkt, &mut addr) });
    unsafe {
        let sent = &Ipx_29_get().LastSent;
        assert_eq!(sent.Command, NetCommandType_NET_ANSWER_PLAYER);
        assert_eq!(sent.U.PlayerInfo.House, HousesType_HOUSE_BAD);
        assert_eq!(sent.U.PlayerInfo.Color, 3);
        assert_eq!(sent.U.PlayerInfo.NameCRC, 35339);
    }
    // Wrong game name and stealth both go unanswered.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_QUERY_PLAYER,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "OtherGame");
    assert!(!unsafe { process_global_packet(&mut pkt, &mut addr) });
    stub_set_int(18, 1);
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_QUERY_GAME,
        ..Default::default()
    };
    assert!(!unsafe { process_global_packet(&mut pkt, &mut addr) });
}

#[test]
fn init_and_shutdown_network() {
    let _g = lock();
    stub_reset();
    stub_set_int(28, 0); // Ipx.InitResult = 0
    assert!(!init_network());
    assert!(unsafe { (*MetaPacket_45_get()).is_null() });
    stub_reset();
    stub_set_int(28, 1);
    stub_set_int(22, GameEnum_GAME_IPX as i32);
    assert!(init_network());
    assert!(unsafe { !(*MetaPacket_45_get()).is_null() });
    stub_set_mplayer_game_name(cstr("SomeGame").as_ptr());
    shutdown_network();
    assert!(unsafe { (*MetaPacket_45_get()).is_null() });
    let mut out = [0 as c_char; 16];
    stub_get_mplayer_game_name(out.as_mut_ptr(), out.len());
    assert_eq!(out[0], 0);
}

#[test]
fn destroy_connection_shifts_players() {
    let _g = lock();
    stub_reset();
    stub_set_int(0, 3);
    for (i, v) in [(0, 10), (1, 20), (2, 30)] {
        stub_set_mplayer_id(i, v);
    }
    for (i, v) in [(0, 0), (1, 1), (2, 2)] {
        stub_set_mplayer_house_arr(i, v);
    }
    for (i, s) in [(0, "A"), (1, "B"), (2, "C")] {
        stub_set_mplayer_name_arr(i, cstr(s).as_ptr());
        stub_set_their_process_time(i, (i + 1) * 100);
    }
    stub_set_house_flags(HousesType_HOUSE_BAD as i32, 1, 0);
    destroy_connection(20, 1);
    assert_eq!(stub_get_int(0), 2);
    assert_eq!(stub_get_mplayer_id(1), 30);
    assert_eq!(
        stub_get_mplayer_house_arr(1),
        HousesType_HOUSE_NEUTRAL as i32
    );
    assert_eq!(stub_get_their_process_time(1), 300);
    assert_eq!(stub_house_is_human(HousesType_HOUSE_BAD as i32), 0);
    assert_eq!(stub_house_is_started(HousesType_HOUSE_BAD as i32), 1);
    assert_eq!(unsafe { Ipx_29_get().DeleteCalls }, 1);
    assert_eq!(unsafe { Ipx_29_get().LastDeleteID }, 20);
    assert_eq!(unsafe { Messages_35_get().AddMessageCalls }, 1);
    let mut out = [0 as c_char; 64];
    unsafe {
        copy_fixed_pub(out.as_mut_ptr(), 64, Messages_35_get().LastMessage.as_ptr());
    }
    assert_eq!(cstr_from(&out), "Connection to CONN20 lost!");
    // error=2 with an absent id: no lost message, count still drops to 1
    // and the just-you-and-me message appears.
    destroy_connection(40, 2);
    assert_eq!(stub_get_int(0), 1);
    assert_eq!(unsafe { Messages_35_get().AddMessageCalls }, 2);
}

fn copy_fixed_pub(dst: *mut c_char, len: usize, src: *const c_char) {
    unsafe {
        let mut n = 0;
        while n < len - 1 && *src.add(n) != 0 {
            *dst.add(n) = *src.add(n);
            n += 1;
        }
        *dst.add(n) = 0;
    }
}

fn cstr_from(buf: &[c_char]) -> String {
    let mut s = Vec::new();
    for &c in buf {
        if c == 0 {
            break;
        }
        s.push(c as u8);
    }
    String::from_utf8_lossy(&s).into_owned()
}

#[test]
fn request_to_join_rejections_and_success() {
    let _g = lock();
    let net = [7u8, 0, 0, 0];
    let node = [3u8, 0, 0, 0, 0, 0];
    // (playername, join_index, isopen, version, isv107, messagebox text)
    let cases: [(&str, i32, i32, u64, i32, i32); 5] = [
        ("Alice", 5, 1, 2, 0, 272), // TXT_NOTHING_TO_JOIN
        ("", 0, 1, 2, 0, 273),      // TXT_NAME_ERROR
        ("Alice", 0, 0, 2, 0, 664), // TXT_GAME_IS_CLOSED
        ("Alice", 0, 1, 1, 0, 276), // TXT_DESTGAME_OUTDATED
        ("Alice", 0, 1, 3, 0, 275), // TXT_YOURGAME_OUTDATED
    ];
    for (name, join_index, isopen, version, isv107, expect_box) in cases {
        stub_reset();
        stub_add_game(
            cstr("Game1").as_ptr(),
            isopen,
            version,
            0,
            net.as_ptr(),
            node.as_ptr(),
        );
        stub_set_int(21, isv107);
        let mut plist: ListClass = unsafe { std::mem::zeroed() };
        let pname = cstr(name);
        let rc = unsafe {
            request_to_join(
                pname.as_ptr() as *mut c_char,
                join_index,
                &mut plist,
                HousesType_HOUSE_BAD,
                4,
            )
        };
        assert_eq!(rc, 0, "case {name}");
        assert_eq!(
            unsafe { *Stub_LastMessageBoxText_93_get() },
            expect_box,
            "case {name}"
        );
        assert_eq!(unsafe { *Stub_MessageBoxCalls_92_get() }, 1, "case {name}");
    }
    // Success under PATCH v1.07 (version 1 matches).
    stub_reset();
    stub_add_game(cstr("Game1").as_ptr(), 1, 1, 0, net.as_ptr(), node.as_ptr());
    stub_set_int(21, 1);
    let mut plist: ListClass = unsafe { std::mem::zeroed() };
    let pname = cstr("Alice");
    let rc = unsafe {
        request_to_join(
            pname.as_ptr() as *mut c_char,
            0,
            &mut plist,
            HousesType_HOUSE_BAD,
            4,
        )
    };
    assert_eq!(rc, 1);
    unsafe {
        let sent = &Ipx_29_get().LastSent;
        assert_eq!(sent.Command, NetCommandType_NET_QUERY_JOIN);
        assert_eq!(sent.U.PlayerInfo.House, HousesType_HOUSE_BAD);
        assert_eq!(sent.U.PlayerInfo.Color, 4);
        assert_eq!(Ipx_29_get().LastAck, 1);
    }
    let mut out = [0 as c_char; 16];
    stub_get_mplayer_name(out.as_mut_ptr(), out.len());
    assert_eq!(cstr_from(&out), "Alice");
}

#[test]
fn send_join_queries_stagger() {
    let _g = lock();
    stub_reset();
    stub_set_tick(1000);
    let net = [1u8, 0, 0, 0];
    let node = [0u8; 6];
    stub_add_game(cstr("Game1").as_ptr(), 1, 2, 0, net.as_ptr(), node.as_ptr());
    send_join_queries(-1, 1, 0);
    assert_eq!(unsafe { Ipx_29_get().SendCalls }, 1);
    assert_eq!(
        unsafe { Ipx_29_get().LastSent.Command },
        NetCommandType_NET_QUERY_GAME
    );
    send_join_queries(-1, 0, 0);
    assert_eq!(unsafe { Ipx_29_get().SendCalls }, 1);
    stub_set_tick(1121);
    send_join_queries(-1, 0, 0);
    assert_eq!(unsafe { Ipx_29_get().SendCalls }, 2);
    send_join_queries(0, 0, 1);
    assert_eq!(
        unsafe { Ipx_29_get().LastSent.Command },
        NetCommandType_NET_QUERY_PLAYER
    );
}

#[test]
fn get_join_responses_flow() {
    let _g = lock();
    stub_reset();
    stub_set_tick(500);
    stub_set_mplayer_name(cstr("Alice").as_ptr());
    let mut gamelist = Box::new(ListClass::default());
    let mut playerlist = Box::new(ColorListClass::default());
    unsafe {
        ListClass::construct_1(
            &raw mut *gamelist,
            103,
            0,
            0,
            10,
            10,
            6,
            std::ptr::null(),
            std::ptr::null(),
        );
        ColorListClass::construct_1(
            &raw mut *playerlist,
            104,
            0,
            0,
            10,
            10,
            6,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
    let mut joinstate: JoinStateType = JoinStateType_JOIN_NOTHING;
    let mut addr = IPXAddressClass::default();
    addr.NetworkNumber[0] = 9;
    addr.NodeAddress[0] = 7;
    // Empty queue.
    assert_eq!(
        unsafe { get_join_responses(&mut joinstate, &raw mut *gamelist, &raw mut *playerlist, -1) },
        JoinEventType_EV_NONE
    );
    // ANSWER_GAME.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_ANSWER_GAME,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "GameOne");
    pkt.U.GameInfo.IsOpen = 1;
    pkt.U.GameInfo.Version = 2;
    stub_push_global_packet(&pkt, &addr);
    assert_eq!(
        unsafe { get_join_responses(&mut joinstate, &raw mut *gamelist, &raw mut *playerlist, -1) },
        JoinEventType_EV_NEW_GAME
    );
    assert_eq!(stub_games_count(), 1);
    assert_eq!(stub_game_isopen(0), 1);
    assert_eq!(stub_game_version(0), 2);
    assert_eq!(stub_game_lasttime(0), 500);
    assert_eq!(unsafe { ListClass::Count(&raw const *gamelist) }, 1);
    // ANSWER_PLAYER (CRC of the selected game's name).
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_ANSWER_PLAYER,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "Bob");
    pkt.U.PlayerInfo.House = HousesType_HOUSE_GOOD;
    pkt.U.PlayerInfo.Color = 2;
    pkt.U.PlayerInfo.NameCRC = 8949; // CRC("GameOne")
    stub_push_global_packet(&pkt, &addr);
    assert_eq!(
        unsafe { get_join_responses(&mut joinstate, &raw mut *gamelist, &raw mut *playerlist, 0) },
        JoinEventType_EV_NEW_PLAYER
    );
    assert_eq!(stub_players_count(), 1);
    assert_eq!(stub_player_house(0), HousesType_HOUSE_GOOD as i32);
    assert_eq!(stub_player_color(0), 2);
    // CONFIRM_JOIN.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_CONFIRM_JOIN,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "GameOne");
    pkt.U.PlayerInfo.House = HousesType_HOUSE_BAD;
    pkt.U.PlayerInfo.Color = 5;
    stub_push_global_packet(&pkt, &addr);
    assert_eq!(
        unsafe { get_join_responses(&mut joinstate, &raw mut *gamelist, &raw mut *playerlist, 0) },
        JoinEventType_EV_STATE_CHANGE
    );
    assert_eq!(joinstate, JoinStateType_JOIN_CONFIRMED);
    assert_eq!(stub_get_int(3), HousesType_HOUSE_BAD as i32);
    assert_eq!(stub_get_int(1), 5);
    // NET_GO.
    let mut pkt = GlobalPacketType {
        Command: NetCommandType_NET_GO,
        ..Default::default()
    };
    fill_name(&mut pkt.Name, "GameOne");
    pkt.U.ResponseTime.OneWay = 33;
    stub_push_global_packet(&pkt, &addr);
    assert_eq!(
        unsafe { get_join_responses(&mut joinstate, &raw mut *gamelist, &raw mut *playerlist, 0) },
        JoinEventType_EV_STATE_CHANGE
    );
    assert_eq!(joinstate, JoinStateType_JOIN_GAME_START);
    assert_eq!(stub_get_u64(0), 33);
}

#[test]
fn remote_connect_cancel_restores_stealth() {
    let _g = lock();
    stub_reset();
    stub_set_mplayer_name(cstr("Alice").as_ptr());
    stub_set_int(18, 1); // NetStealth was on
    stub_set_u64(1, 10); // Ipx.ResponseTimeScript
    stub_push_key(0x101B); // KN_ESC
    assert!(!remote_connect());
    // Entry timing (30,-1,600) is overwritten at dialog exit by
    // Set_Timing(Response+2, -1, Response*4) = (12,-1,40).
    assert_eq!(unsafe { Ipx_29_get().TimingRetry }, 12);
    assert_eq!(unsafe { Ipx_29_get().TimingMaxRetries }, -1);
    assert_eq!(unsafe { Ipx_29_get().TimingTimeout }, 40);
    assert_eq!(unsafe { *Stub_ReadSettingsCalls_87_get() }, 1);
    assert_eq!(unsafe { *Stub_WriteSettingsCalls_88_get() }, 0);
    assert_eq!(stub_get_int(18), 1); // stealth restored
    assert_eq!(stub_get_int(17), 0); // NetOpen closed
}

#[test]
fn net_join_dialog_new_path() {
    let _g = lock();
    stub_reset();
    stub_set_mplayer_name(cstr("Alice").as_ptr());
    stub_push_key(107 | 0x8000); // BUTTON_NEW | KN_BUTTON
    assert_eq!(net_join_dialog(), 1);
}

#[test]
fn reconnect_dialog_fresh_prints() {
    let _g = lock();
    stub_reset();
    net_reconnect_dialog(0, 1, 0, 9);
    assert_eq!(unsafe { *Stub_TextPrintCalls_97_get() }, 4);
    assert_eq!(unsafe { *Stub_DialogBoxCalls_104_get() }, 1);
    let before = unsafe { *Stub_TextPrintCalls_97_get() };
    net_reconnect_dialog(0, 0, 0, 4);
    assert_eq!(unsafe { *Stub_TextPrintCalls_97_get() } - before, 1);
}

#[test]
fn wait_for_focus_paths() {
    let _g = lock();
    stub_reset();
    stub_set_int(19, 1);
    wait_for_focus();
    assert_eq!(unsafe { *Stub_ShowWindowCalls_114_get() }, 1);
    assert_eq!(unsafe { *Stub_DebugStringCalls_95_get() }, 0);
    stub_reset();
    stub_set_int(19, 0);
    stub_set_int(37, 1); // SurfacesRestored
    stub_set_focus_after_checks(3);
    wait_for_focus();
    assert_eq!(unsafe { *Stub_FocusChecks_112_get() }, 3);
    assert_eq!(stub_get_int(37), 0);
}

#[test]
fn clear_lists_empty_the_vectors() {
    let _g = lock();
    stub_reset();
    let net = [1u8, 0, 0, 0];
    let node = [0u8; 6];
    stub_add_game(cstr("g1").as_ptr(), 1, 2, 100, net.as_ptr(), node.as_ptr());
    stub_add_player(cstr("p1").as_ptr(), 0, 2, 5, net.as_ptr(), node.as_ptr());
    let mut gamelist = Box::new(ListClass::default());
    let mut playerlist = Box::new(ListClass::default());
    unsafe {
        ListClass::construct_1(
            &raw mut *gamelist,
            103,
            0,
            0,
            10,
            10,
            6,
            std::ptr::null(),
            std::ptr::null(),
        );
        ListClass::construct_1(
            &raw mut *playerlist,
            104,
            0,
            0,
            10,
            10,
            6,
            std::ptr::null(),
            std::ptr::null(),
        );
        let item1 = CString::new("g1").unwrap().into_raw();
        let item2 = CString::new("p1").unwrap().into_raw();
        ListClass::Add_Item_3(&raw mut *gamelist, item1);
        ListClass::Add_Item_3(&raw mut *playerlist, item2);
        clear_game_list(&raw mut *gamelist);
        clear_player_list(&raw mut *playerlist);
    }
    assert_eq!(stub_games_count(), 0);
    assert_eq!(stub_players_count(), 0);
    assert_eq!(unsafe { ListClass::Count(&raw const *gamelist) }, 0);
    assert_eq!(unsafe { ListClass::Count(&raw const *playerlist) }, 0);
}
