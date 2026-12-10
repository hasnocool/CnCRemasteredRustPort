//! `FlasherClass` reference tests -- Tiberian Dawn twin.
//!
//! Every value here is **read off the shipped function, not guessed** — the
//! extraction in `cpp/extracted/flasher_td/` was compiled and asked, and the
//! differential harness (`cpp/harness/flasher_td_diff.cpp`) drives the same
//! sequences through the C++ and this translation to prove they answer alike.
//!
//! **Constant sweep:** this test asserts the Tiberian Dawn constants directly.
//! `HOUSE_COUNT` is the count of `DEFINES.H`'s `HousesType` enumerators and is
//! **10** here -- Red Alert's twin is 20 -- and it is both the array bound and
//! the loop bound. The shipped header also fixes `FlashCount:7`, so the total
//! wraps at 128; a first reading of "count" that misses the bitfield width would
//! get 128 wrong.

use cnc_flasher_td::{run_to_the_end, Flasher, FLASH_COUNT_MASK, HOUSE_COUNT};

/// `HOUSE_COUNT` is 10: the count of the Tiberian Dawn `HousesType` enumerators
/// (`HOUSE_GOOD=0` through `HOUSE_MULTI6=9`). The Red Alert twin is 20, so a
/// carried-over value would be wrong. It is the array bound and both loop bounds.
#[test]
fn house_count_is_ten_not_red_alerts_twenty() {
    assert_eq!(HOUSE_COUNT, 10);
    assert_ne!(
        HOUSE_COUNT, 20,
        "carrying Red Alert's 20 here is the hazard"
    );
}

/// A fresh flasher: no count, not blushing, no player above zero.
#[test]
fn a_fresh_flasher_has_nothing_to_report() {
    let mut f = Flasher::new();
    assert_eq!(f.flash_count(), 0);
    assert!(!f.is_blushing());
    assert_eq!(f.flashing_flags(), 0);
    assert!(!f.process(), "a flasher with no count reports false");
    assert!(!f.is_blushing());
    assert_eq!(f.flashing_flags(), 0);
}

/// `Process` walks the count down one tick at a time and reports true until it
/// reaches zero. The run length is therefore exactly the count.
#[test]
fn a_count_walks_down_to_zero() {
    for start in [1u32, 2, 3, 4, 5, 8, 127] {
        let mut f = Flasher::new();
        f.set_flash_count(start);
        let mut ticks = 0;
        while f.process() {
            ticks += 1;
            assert!(ticks < 256, "the run must end");
        }
        assert_eq!(ticks, start, "the run is as long as the count");
        assert_eq!(f.flash_count(), 0, "and the count is exhausted");
    }
}

/// `IsBlushing` is set on the ticks where the count *after* the decrement is odd.
///
/// The shipped rule is `if (FlashCount & 0x01)` **after** `FlashCount--`, so a
/// count of 4 leaves it set on the first tick (3 is odd) and clear on the last
/// (0 is even). A complete run always ends on the decrement to zero, so the flag
/// at the end of a run is always clear -- not a "parity of the starting count"
/// reading.
#[test]
fn blushing_follows_the_parity_of_the_count_after_the_decrement() {
    let mut f = Flasher::new();
    f.set_flash_count(4);
    let mut seen = Vec::new();
    while f.process() {
        seen.push(f.is_blushing());
    }
    assert_eq!(seen, vec![true, false, true, false]);
    assert!(!f.is_blushing(), "so a complete run never ends blushing");

    let mut one = Flasher::new();
    one.set_flash_count(1);
    assert!(one.process());
    assert!(!one.is_blushing());
    assert!(!one.process(), "and that was the last tick");
}

/// The per-player counts walk down on every tick, whether or not the total is
/// above zero -- the shipped split, and why a flasher with no total still has
/// something to `Process`.
#[test]
fn per_player_counts_walk_down_whatever_the_total() {
    let mut f = Flasher::new();
    f.set_count_for(3, 2);
    assert_eq!(f.count_for(3), 2);
    assert_eq!(f.flashing_flags(), 1 << 3);

    assert!(!f.process(), "the total is zero, so the tick reports false");
    assert_eq!(
        f.count_for(3),
        1,
        "and the player's count walked down anyway"
    );
    assert_eq!(f.flashing_flags(), 1 << 3);

    assert!(!f.process());
    assert_eq!(f.count_for(3), 0, "and again");
    assert_eq!(f.flashing_flags(), 0, "and now no player is above zero");
}

/// `Get_Flashing_Flags` is one bit per player whose count is above zero, over
/// all of `HOUSE_COUNT` of them -- so the word is as wide as the count, not as
/// wide as the players that happen to be flashing. The sweep is every house.
#[test]
fn the_flags_word_is_one_bit_per_house() {
    for p in 0..HOUSE_COUNT {
        let mut f = Flasher::new();
        f.set_count_for(p, 1);
        assert_eq!(
            f.flashing_flags(),
            1u32 << p,
            "house must produce exactly its own bit"
        );
    }

    let mut all = Flasher::new();
    for p in 0..HOUSE_COUNT {
        all.set_count_for(p, 1);
    }
    assert_eq!(
        all.flashing_flags(),
        (1u32 << HOUSE_COUNT) - 1,
        "all ten players produce all ten bits"
    );
    assert_eq!(all.flashing_flags(), 0x3FF, "which is 0x3ff, not 20 bits");

    assert!(!all.process());
    assert_eq!(all.flashing_flags(), 0);
}

/// `FlashCount` is a 7-bit bitfield: an assignment keeps the low seven bits, so
/// 128 becomes 0 and 127 is the largest count. This is the value a first reading
/// that treats it as a plain `unsigned` would get wrong.
#[test]
fn flash_count_wraps_at_the_shipped_seven_bit_width() {
    let mut f = Flasher::new();
    f.set_flash_count(127);
    assert_eq!(
        f.flash_count(),
        127,
        "127 is the largest count the field holds"
    );
    assert!(f.process());
    assert_eq!(f.flash_count(), 126);

    f.set_flash_count(128);
    assert_eq!(f.flash_count(), 0, "128 truncates to 0 in a 7-bit field");
    assert!(!f.process(), "so a count of 128 has nothing to tick");

    f.set_flash_count(255);
    assert_eq!(f.flash_count(), 127, "255 keeps the low seven bits");
    assert_eq!(f.flash_count(), 255 & FLASH_COUNT_MASK);
}

/// The two halves run independently: a total above zero and a player above zero
/// walk down on their own schedules, and neither affects the other's flag.
#[test]
fn the_total_and_the_players_run_independently() {
    let mut f = Flasher::new();
    f.set_flash_count(2);
    f.set_count_for(9, 5);

    assert!(
        f.process(),
        "the total is above zero, so the tick reports true"
    );
    assert_eq!(f.flash_count(), 1);
    assert_eq!(f.count_for(9), 4, "and the player's count walked too");
    assert_eq!(f.flashing_flags(), 1 << 9);

    assert!(f.process());
    assert_eq!(f.flash_count(), 0);
    assert_eq!(f.count_for(9), 3);

    assert!(!f.process(), "and now the total is exhausted");
    assert_eq!(f.count_for(9), 2, "but the player's count still walks");
    assert_eq!(f.flashing_flags(), 1 << 9);
}

/// `HOUSE_COUNT` bounds the array: an index outside it is not written.
#[test]
fn an_out_of_range_player_is_not_written() {
    let mut f = Flasher::new();
    f.set_count_for(HOUSE_COUNT + 5, 3);
    assert_eq!(
        f.count_for(HOUSE_COUNT + 5),
        0,
        "an index past HOUSE_COUNT is refused, not written"
    );
    assert_eq!(f.flashing_flags(), 0);
    f.set_count_for(HOUSE_COUNT - 1, 1);
    assert_eq!(f.count_for(HOUSE_COUNT - 1), 1);
    assert_eq!(
        f.flashing_flags(),
        1 << (HOUSE_COUNT - 1),
        "and the last legal house is bit 9"
    );
}

/// The whole module, run end to end through the wrapper: a flasher set up the
/// way the game sets one, ticked to exhaustion, with the final state checked.
#[test]
fn a_full_run_ends_where_the_shipped_one_does() {
    let mut f = Flasher::new();
    f.set_flash_count(7);
    f.set_count_for(1, 7);
    f.set_count_for(4, 3);
    f.set_count_for(9, 2);

    let (final_count, final_flag) = run_to_the_end(&mut f);
    assert_eq!(final_count, 0, "the total is exhausted");
    assert_eq!(f.count_for(1), 0, "and every player's is too");
    assert_eq!(f.count_for(4), 0);
    assert_eq!(f.count_for(9), 0);
    assert_eq!(f.flashing_flags(), 0);
    assert!(
        !final_flag,
        "a complete run always ends on the decrement to zero"
    );
}
