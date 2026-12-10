use cnc_score_td::{
    cnc_score_td_call_back_delay, cnc_score_td_free_score, cnc_score_td_infantry_man,
    cnc_score_td_multi_presentation, cnc_score_td_new_score, cnc_score_td_presentation,
    cnc_score_td_push_key_at, cnc_score_td_reset, cnc_score_td_score_field,
    cnc_score_td_set_build_level, cnc_score_td_set_down, cnc_score_td_set_hall_available,
    cnc_score_td_set_hall_entry, cnc_score_td_set_house_stats, cnc_score_td_set_jurassic,
    cnc_score_td_set_logic, cnc_score_td_set_mplayer, cnc_score_td_set_mplayer_cur_game,
    cnc_score_td_set_player_house, cnc_score_td_set_scenario, cnc_score_td_set_thingies,
    mplayer_score, record, snapshot_hall, DoType_DO_GUN_DEATH, DoType_DO_WALK,
    HousesType_HOUSE_BAD, HousesType_HOUSE_GOOD, HousesType_HOUSE_NEUTRAL,
    InfantryType_INFANTRY_C1, InfantryType_INFANTRY_E1, InfantryType_INFANTRY_E5, OP_PLAY_SAMPLE,
    TXT_SCORE_TIME, TXT_SCORE_TIMEFORMAT1,
};
use std::ffi::c_char;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn name_hash(name: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for &b in name.as_bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

fn gdi_fixture() {
    unsafe {
        cnc_score_td_set_player_house(0);
        cnc_score_td_set_house_stats(0, 10, 3, 5000, 10000, 7000);
        cnc_score_td_set_house_stats(1, 20, 5, 3000, 8000, 2000);
        cnc_score_td_set_house_stats(2, 4, 1, 0, 0, 0);
        let owners: [i32; 12] = [0, 0, 0, 0, 1, 1, 2, 0, 1, 0, 2, 1];
        cnc_score_td_set_logic(12, owners.as_ptr());
        cnc_score_td_set_build_level(2);
        cnc_score_td_set_scenario(5);
    }
}

fn nod_fixture() {
    unsafe {
        cnc_score_td_set_player_house(1);
        cnc_score_td_set_house_stats(0, 15, 4, 4000, 9000, 3000);
        cnc_score_td_set_house_stats(1, 25, 7, 6000, 12000, 9500);
        cnc_score_td_set_house_stats(2, 6, 2, 0, 0, 0);
        let owners: [i32; 12] = [1, 1, 1, 0, 1, 2, 1, 0, 1, 2, 0, 0];
        cnc_score_td_set_logic(12, owners.as_ptr());
        cnc_score_td_set_build_level(1);
        cnc_score_td_set_scenario(9);
    }
}

#[test]
fn the_shipped_constants_are_the_tiberian_dawn_values() {
    let _g = serial();
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    assert_eq!(HousesType_HOUSE_NEUTRAL, 2);
    assert_eq!(InfantryType_INFANTRY_E1, 0);
    assert_eq!(InfantryType_INFANTRY_E5, 4);
    assert_eq!(InfantryType_INFANTRY_C1, 7);
    assert_eq!(DoType_DO_WALK, 3);
    assert_eq!(DoType_DO_GUN_DEATH, 22);
    assert_eq!(TXT_SCORE_TIME, 580);
    assert_eq!(TXT_SCORE_TIMEFORMAT1, 592);
}

#[test]
fn gdi_ratings_enter_the_hall_and_the_typed_name_is_kept() {
    let _g = serial();
    unsafe {
        cnc_score_td_reset();
        gdi_fixture();
        cnc_score_td_push_key_at(1350, 'A' as i32);
        cnc_score_td_push_key_at(1400, 'B' as i32);
        cnc_score_td_push_key_at(1450, 0x1008);
        cnc_score_td_push_key_at(1500, 'C' as i32);
        cnc_score_td_push_key_at(1550, 0x100D);
        let score = cnc_score_td_new_score(266400);
        cnc_score_td_presentation(score);
        snapshot_hall();
        let rec = &*record();
        assert_eq!(cnc_score_td_score_field(score, 2), 10, "GKilled");
        assert_eq!(cnc_score_td_score_field(score, 1), 20, "NKilled");
        assert_eq!(cnc_score_td_score_field(score, 3), 4, "CKilled");
        assert_eq!(cnc_score_td_score_field(score, 5), 3, "GBKilled");
        assert_eq!(cnc_score_td_score_field(score, 4), 5, "NBKilled");
        assert_eq!(cnc_score_td_score_field(score, 6), 1, "CBKilled");
        assert_eq!(cnc_score_td_score_field(score, 8), 5000, "GHarvested");
        assert_eq!(cnc_score_td_score_field(score, 7), 3000, "NHarvested");
        // Leadership 31, efficiency 47: ((31*40 + 4600 + 47*14) / 100) * 3 = 192.
        assert_eq!(rec.HallScore[0], 192);
        assert_eq!(rec.HallLevel[0], 5);
        assert_eq!(rec.HallScore[1], 0);
        assert_eq!(rec.HallNameHash[0], name_hash("AC"));
        assert_eq!(rec.InputExhausted, 0);
        assert_eq!(rec.Ticks, 1550);
        assert!(rec.OpCounts[OP_PLAY_SAMPLE as usize] > 0);
        cnc_score_td_free_score(score);
    }
}

#[test]
fn nod_total_enters_at_the_bottom_of_the_full_hall() {
    let _g = serial();
    unsafe {
        cnc_score_td_reset();
        nod_fixture();
        cnc_score_td_set_hall_available(1);
        let names: [*const c_char; 7] = [
            c"ACE".as_ptr(),
            c"BOB".as_ptr(),
            c"CAT".as_ptr(),
            c"DAN".as_ptr(),
            c"EVE".as_ptr(),
            c"FAY".as_ptr(),
            c"GIL".as_ptr(),
        ];
        let scores: [i32; 7] = [900, 800, 700, 600, 500, 400, 300];
        for i in 0..7 {
            cnc_score_td_set_hall_entry(i as i32, scores[i], i as i32 + 1, names[i]);
        }
        cnc_score_td_push_key_at(8000, 0x100D);
        let score = cnc_score_td_new_score(5400);
        cnc_score_td_presentation(score);
        snapshot_hall();
        let rec = &*record();
        assert_eq!(cnc_score_td_score_field(score, 2), 15, "GKilled");
        assert_eq!(cnc_score_td_score_field(score, 1), 25, "NKilled");
        assert_eq!(cnc_score_td_score_field(score, 8), 4000, "GHarvested");
        assert_eq!(cnc_score_td_score_field(score, 7), 6000, "NHarvested");
        // Leadership 24, efficiency 53: ((24*40 + 4600 + 53*14) / 100) * 2 = 126.
        // The shipped last-entry zeroing lets it in at index 6, level 9.
        for i in 0..6 {
            assert_eq!(rec.HallScore[i], scores[i], "hall[{i}] untouched");
        }
        assert_eq!(rec.HallScore[6], 126);
        assert_eq!(rec.HallLevel[6], 9);
        assert_eq!(rec.InputExhausted, 0);
        // The NOD casualties graph ran the infantry-men to their deaths.
        let mut dead = 0;
        for idx in 0..15 {
            if cnc_score_td_infantry_man(idx, 0) == -1 {
                dead += 1;
            }
        }
        assert!(dead > 0, "expected dead infantrymen after the NOD graph");
        cnc_score_td_free_score(score);
    }
}

#[test]
fn multi_presentation_prints_the_table_and_shifts_at_the_maximum() {
    let _g = serial();
    unsafe {
        // Plain table.
        cnc_score_td_reset();
        cnc_score_td_set_mplayer_cur_game(2);
        cnc_score_td_set_mplayer(0, c"ACE".as_ptr(), 3, 0, 10, 20, -1, 5);
        cnc_score_td_set_mplayer(1, c"BOB".as_ptr(), 1, 2, 7, -1, 9, 11);
        cnc_score_td_set_mplayer(3, c"CAT".as_ptr(), 5, 4, 1, 2, 3, 4);
        cnc_score_td_push_key_at(5000, 0x100D);
        cnc_score_td_multi_presentation();
        let rec = &*record();
        assert_eq!(rec.InputExhausted, 0);
        assert!(rec.CallBacks > 0);
        assert_eq!((*mplayer_score())[0].Kills[0], 10);

        // At MAX_MULTI_GAMES-1 the kills columns shift left first.
        cnc_score_td_reset();
        cnc_score_td_set_mplayer_cur_game(3);
        cnc_score_td_set_mplayer(0, c"ACE".as_ptr(), 3, 0, 10, 20, 30, 5);
        cnc_score_td_set_mplayer(1, c"BOB".as_ptr(), 1, 2, 7, 8, 9, 11);
        cnc_score_td_push_key_at(5000, 0x100D);
        cnc_score_td_multi_presentation();
        let rec = &*record();
        assert_eq!(rec.InputExhausted, 0);
        assert_eq!((*mplayer_score())[0].Kills[0], 20);
        assert_eq!((*mplayer_score())[0].Kills[1], 30);
        assert_eq!((*mplayer_score())[1].Kills[0], 8);
    }
}

#[test]
fn jurassic_presentation_returns_before_recording() {
    let _g = serial();
    unsafe {
        cnc_score_td_reset();
        gdi_fixture();
        cnc_score_td_set_thingies(1);
        cnc_score_td_set_jurassic(1);
        let score = cnc_score_td_new_score(266400);
        cnc_score_td_presentation(score);
        let rec = &*record();
        assert_eq!(rec.TotalEvents, 0);
        assert_eq!(cnc_score_td_score_field(score, 2), 0, "GKilled untouched");
        cnc_score_td_free_score(score);
    }
}

#[test]
fn call_back_delay_runs_its_ticks_and_ctrl_q_latches() {
    let _g = serial();
    unsafe {
        cnc_score_td_reset();
        cnc_score_td_call_back_delay(30);
        assert_eq!((*record()).Ticks, 30);

        cnc_score_td_reset();
        cnc_score_td_set_down(1, 1);
        cnc_score_td_call_back_delay(30);
        cnc_score_td_call_back_delay(30);
        assert_eq!((*record()).Ticks, 2);
    }
}
