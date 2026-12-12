//! Parity pins for `REDALERT/SESSION.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/session_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! Shipped gates pinned here: `FIXIT_MULTI_SAVE` (Pipe/Straw
//! save-load carries CommProtocol/MaxAhead/FrameSendRate/
//! DesiredFrameRate first), `FIXIT_CSII` + `FIXIT_VERSION_3`
//! (scenario descriptions: official=true with the counterstrike
//! flag from the filename, CSTRIKE/AFTMATH packets gated on
//! installed checks), `TEN`/`MPATH` are 0 (no TEN/MPATH builders),
//! `Read_MultiPlayer_Settings` is `#if (0)` and
//! `Write_MultiPlayer_Settings` is `#ifdef NEVER` (both empty),
//! `Create_Connections` body is `#if (0)` (returns 1),
//! `Compute_Unique_ID` returns 1.

use cnc_session::*;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn snap(s: &SessionObj) -> [i64; SNAPSHOT_LEN] {
    snapshot_values(s.raw())
}

fn suite_body() {
    unsafe {
        // --- Constructor defaults (SESSION.CPP:150-235) ---
        record_reset();
        let mut s = SessionObj::new();
        let v = snap(&s);
        assert_eq!(v[0], 0); // Type = GAME_NORMAL
        assert_eq!(v[1], 1); // CommProtocol = COMM_PROTOCOL_MULTI_E_COMP
        assert_eq!(v[13], 8); // House = HOUSE_GOOD (RA enum)
        assert_eq!(v[16], 8); // MaxPlayers
        assert_eq!(v[18], 5); // MaxAhead
        assert_eq!(v[19], 3); // FrameSendRate = DEFAULT_FRAME_SEND_RATE
        assert_eq!(v[37], 1); // NetProtect
        assert_eq!(v[39], 528); // MetaSize = MAX_IPX_PACKET_SIZE (stub)
        assert_eq!(v[42], 0x2f8); // SerialDefaults.Port
        assert_eq!(v[43], 3); // SerialDefaults.IRQ
        assert_eq!(v[44], 9600); // SerialDefaults.Baud
        assert_eq!(v[56 - 33], 0x7fff_ffff); // TrapFrame (slot 23)
        assert_eq!(v[24], -1); // TrapObjType = RTTI_NONE (stub)
        assert_eq!(v[69], hash_str("RECORD.BIN")); // RecordFile name
        assert_eq!(v[80], 1); // CountMin[0]
        assert_eq!(v[81], 0); // CountMin[1]
        assert_eq!(v[82], 50); // CountMax[0]
        assert_eq!(v[83], 12); // CountMax[1]
        assert_eq!(v[116], hash_str("Game?")); // GlobalPacketNames[0]
        assert_eq!(v[118], hash_str("T")); // DialMethodCheck[0]

        // --- Empty / constant methods ---
        s.init();
        s.read_multiplayer_settings(); // #if (0) in shipped source
        s.write_multiplayer_settings(); // #ifdef NEVER in shipped source
        assert_eq!(s.create_connections(), 1); // #if (0) body, returns 1
        assert_eq!(s.compute_unique_id(), 1); // returns 1 with rest #if (0)
        assert_eq!(snap(&s), v);
        drop(s);

        // --- Am_I_Master over global Session.MaxPlayers + PlayerPtr ---
        // HOUSE_MULTI1 = 12, HOUSE_MULTI2 = 13 (RA HousesType).
        record_reset();
        session_maxplayers_set(4);
        let mut s = SessionObj::new();
        assert!(!s.am_i_master()); // no human house
        let v = snap(&s);
        assert_eq!(v[100], 4); // As_Pointer called once per house checked
        assert_eq!(v[101], 15); // last checked = HOUSE_MULTI4
        drop(s);

        record_reset();
        session_maxplayers_set(4);
        house_set(13, 1);
        player_set(13);
        let mut s = SessionObj::new();
        assert!(s.am_i_master()); // first human (MULTI2) is the player
        drop(s);

        record_reset();
        session_maxplayers_set(4);
        house_set(13, 1);
        player_set(12);
        let mut s = SessionObj::new();
        assert!(!s.am_i_master()); // first human is not the player
        drop(s);

        // --- Save/Load Pipe/Straw (FIXIT_MULTI_SAVE) ---
        record_reset();
        let s = SessionObj::new();
        set_field(s.raw(), 1, 0); // CommProtocol SINGLE
        set_field(s.raw(), 18, 9); // MaxAhead
        set_field(s.raw(), 19, 4); // FrameSendRate
        set_field(s.raw(), 20, 30); // DesiredFrameRate
        set_field(s.raw(), 11, 3); // PrefColor
        set_field(s.raw(), 12, 5); // ColorIdx
        set_field(s.raw(), 13, 2); // House = HOUSE_USSR
        set_field(s.raw(), 17, 4); // NumPlayers
        set_field(s.raw(), 3, 1); // Bases
        set_field(s.raw(), 4, 5000); // Credits
        set_field(s.raw(), 5, 1); // Tiberium
        set_field(s.raw(), 7, 1); // Ghosts
        set_field(s.raw(), 8, 7); // UnitCount
        set_field(s.raw(), 9, 2); // AIPlayers
        set_field(s.raw(), 14, 1); // ObiWan
        set_field(s.raw(), 22, 1); // EmergencySave
        assert_eq!(s.save_pipe(), 1);
        let v = snap(&s);
        assert_eq!(v[84], 17); // Put calls: 4 (FIXIT_MULTI_SAVE) + 13
        assert_eq!(v[85], 59); // bytes: 4+4+4+4 + 1+1+1+4 + 7*4 + 4+4 (Win32 long = 4B)
        let saved: Vec<u8> = record_get().as_ref().unwrap().PipeData[..59].to_vec();
        drop(s);

        record_reset();
        straw_set(&saved);
        let mut s = SessionObj::new();
        assert_eq!(s.load_straw(), 1);
        let v = snap(&s);
        assert_eq!(v[87], 17); // Get calls
        assert_eq!(v[88], 59); // StrawPos consumed everything
        assert_eq!(v[1], 0); // CommProtocol restored
        assert_eq!(v[18], 9); // MaxAhead restored (FIXIT_MULTI_SAVE)
        assert_eq!(v[20], 30); // DesiredFrameRate restored
        assert_eq!(v[13], 2); // House restored
        assert_eq!(v[4], 5000); // Credits restored
        assert_eq!(v[9], 2); // AIPlayers restored
        drop(s);

        // --- Save/Load CCFileClass (with Players nodes) ---
        record_reset();
        let s = SessionObj::new();
        set_field(s.raw(), 0, 3); // Type = GAME_IPX
        set_field(s.raw(), 19, 7); // FrameSendRate
        set_field(s.raw(), 4, 12345); // Credits
        set_field(s.raw(), 17, 3); // NumPlayers
        players_add_node(s.raw(), "P0", 100, 1, 0, 12, -1);
        players_add_node(s.raw(), "P1", 101, 2, 1, 13, -1);
        assert_eq!(s.save_ccfile(), 1);
        let v = snap(&s);
        assert_eq!(v[89], 19); // Writes: 16 fields + count + 2 nodes
        assert_eq!(v[76], 2); // Players.Count
        let wlen = v[90] as usize;
        let saved: Vec<u8> = record_get().as_ref().unwrap().FileWriteData[..wlen].to_vec();
        drop(s);

        record_reset();
        file_read_set(&saved);
        let mut s = SessionObj::new();
        assert_eq!(s.load_ccfile(), 1);
        let v = snap(&s);
        assert_eq!(v[92], 19); // Reads mirror the writes
        assert_eq!(v[76], 2); // Players restored
        assert_eq!(v[0], 3); // Type restored
        assert_eq!(v[19], 7); // FrameSendRate restored
        assert_eq!(v[4], 12345); // Credits restored
        drop(s);

        // --- Read/Free_Scenario_Descriptions (scripted scan) ---
        record_reset();
        file_set("MISSIONS.PKT", 1);
        ini_set("MISSIONS.PKT", "Missions", "SCM01.MPR", "Alpha Map");
        ini_set("MISSIONS.PKT", "Missions", "SCM25.MPR", "Bravo Map");
        ini_set("MISSIONS.PKT", "Missions", "SCMJGEA.MPR", "Charlie");
        find_add("*.PKT", "EXTRA.PKT", "EXTRA.PKT");
        ini_set("EXTRA.PKT", "Missions", "SCM99.MPR", "Extra Map");
        counterstrike_set(1);
        file_set("CSTRIKE.PKT", 1);
        ini_set("CSTRIKE.PKT", "Missions", "SCM26.MPR", "CS Map");
        aftermath_set(1);
        file_set("AFTMATH.PKT", 1);
        ini_set("AFTMATH.PKT", "Missions", "SCMAAA.MPR", "AM Map");
        find_add("*.MPR", "LOOSE1.MPR", "LOOSE1.MPR");
        ini_set("LOOSE1.MPR", "Basic", "Name", "Loose One");
        ini_set("LOOSE1.MPR", "Digest", "1", "digest123");
        ini_set("LOOSE1.MPR", "Basic", "Official", "1");
        let mut s = SessionObj::new();
        s.read_scenario_descriptions();
        let v = snap(&s);
        // MISSIONS.PKT(3) + *.PKT(1) + CSTRIKE(1) + AFTMATH(1) + *.MPR(1)
        assert_eq!(v[74], 7); // Scenarios.Count
        assert_eq!(v[120], hash_str("Alpha Map"));
        assert_eq!(v[121], hash_str("SCM01.MPR"));
        assert_eq!(v[122], hash_str("NODIGEST")); // digest NULL in PKT path
        assert_eq!(v[123], 1); // official (FIXIT_VERSION_3 branch)
        assert_eq!(v[124], 0); // not counterstrike (SCM01)
        assert_eq!(v[125], hash_str("Bravo Map"));
        assert_eq!(v[126], hash_str("SCM25.MPR"));
        assert_eq!(v[129], 1); // expansion = Is_Mission_Counterstrike(SCM25)
        s.free_scenario_descriptions();
        assert_eq!(snap(&s)[74], 0);
        drop(s);

        // --- Trap_Object ---
        record_reset();
        for t in 0..6 {
            trap_count_set(t, 3);
        }
        trap_object_set(5, 1, 0x2222, 5); // Units[1]
        trap_object_set(5, 2, 0x1111, 7); // Units[2]
        trap_object_set(0, 1, 0x3333, 9); // Aircraft[1]
        let mut s = SessionObj::new();
        set_field(s.raw(), 24, 6); // TrapObjType = RTTI_UNIT (stub)
        set_field(s.raw(), 25, 0x1111); // TrapCoord
        set_field(s.raw(), 26, 999); // TrapTarget
        s.trap_object();
        let v = snap(&s);
        assert_eq!(v[63], 0); // TrapObject.Ptr.All set
        assert_eq!(v[64], 5 * 16 + 2); // Units[2] by coord
        set_field(s.raw(), 25, 0x9999);
        set_field(s.raw(), 26, 5);
        s.trap_object();
        assert_eq!(snap(&s)[64], 5 * 16 + 1); // Units[1] by target
        set_field(s.raw(), 24, -1); // RTTI_NONE: search all trackers
        set_field(s.raw(), 25, 0x3333);
        set_field(s.raw(), 26, 999);
        s.trap_object();
        let v = snap(&s);
        assert_eq!(v[64], 1); // Aircraft[1] found first
        assert_eq!(v[24], 1); // TrapObjType updated to RTTI_AIRCRAFT
        set_field(s.raw(), 25, 0x7777);
        s.trap_object();
        assert_eq!(snap(&s)[63], 1); // miss: ptr cleared
        drop(s);

        // --- MultiMission Draw_It branches ---
        record_reset();
        let s = SessionObj::new();
        let mm = new_multimission("SCM01.MPR", "Draw Desc", None, true, false);
        multimission_draw(mm, 10, 20, 100, 16, true, 0x0006); // TPF_6PT_GRAD
        let v = snap(&s);
        assert_eq!(v[102], 1); // FillRectCalls (selected grad)
        assert_eq!(v[103], 77); // scheme Shadow (stub)
        assert_eq!(v[105], 0x2006); // flags | TPF_BRIGHT_COLOR
        assert_eq!(v[112], hash_str("Draw Desc"));
        multimission_draw(mm, 10, 20, 100, 16, false, 0x0006);
        let v = snap(&s);
        assert_eq!(v[102], 1); // no fill when unselected
        assert_eq!(v[105], 0x1006); // flags | TPF_MEDIUM_COLOR
        multimission_draw(mm, 10, 20, 100, 16, false, 0x4006); // | TPF_USE_GRAD_PAL
        assert_eq!(snap(&s)[105], 0x4006); // unchanged
        multimission_draw(mm, 10, 20, 100, 16, true, 0x0002); // plain font
        let v = snap(&s);
        assert_eq!(v[107], 101); // ColorRemaps[PCOLOR_DIALOG_BLUE].Shadow
        multimission_draw(mm, 10, 20, 100, 16, false, 0x0002);
        assert_eq!(snap(&s)[107], 102); // ColorRemaps[PCOLOR_GREY].Shadow
        destroy_multimission(mm);
        drop(s);

        // --- Is_Mission_* (shipped filename rules) ---
        let cases: [(&str, bool, bool, bool); 7] = [
            ("SCM001.MPR", false, false, false),
            ("SCM025.MPR", true, false, false),
            ("SCM25.MPR", true, false, false),
            ("SCM01.MPR", false, false, false),
            ("SCMJGEA.MPR", false, true, false),
            ("SCMKAA.MPR", false, true, true),
            ("SCMM99.MPR", false, false, false),
        ];
        for (name, cs, am, big) in cases {
            assert_eq!(is_mission_counterstrike(name), cs, "cs {name}");
            assert_eq!(is_mission_aftermath(name), am, "am {name}");
            assert_eq!(is_mission_126x126(name), big, "126 {name}");
        }

        // --- One_Time with no scenario files ---
        record_reset();
        file_set("MISSIONS.PKT", 0);
        let mut s = SessionObj::new();
        s.one_time();
        let v = snap(&s);
        assert_eq!(v[10], 1); // UniqueID = Compute_Unique_ID() = 1
        assert_eq!(v[74], 0); // no scenarios found
        drop(s);
    }
}

#[test]
fn session_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}
