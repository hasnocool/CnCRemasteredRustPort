//! `FlasherClass` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/flasher_diff.cpp`), which drives the original C++ and this
//! translation through the same sequences: the same `Process` ticks, the same
//! `FlashCount` and per-player counts, and the same flag words.
//!
//! The interesting coverage is the two halves of `Process` disagreeing, because
//! that is where a translation of one and not the other shows up: the per-player
//! counts walk down on *every* tick, whether or not the total is above zero, and
//! the total only walks down while it is. `IsBlushing` is set on the odd ticks
//! that follow a decrement -- so a count of 4 leaves it false and a count of 3
//! leaves it true.

use cnc_flasher::{run_to_the_end, Flasher, HOUSE_COUNT};

/// `HOUSE_COUNT` is 20: the count of the `HousesType` enumerators in `Defines.H`.
/// It is the array bound and both loop bounds, so a wrong number changes every
/// answer the module gives.
#[test]
fn house_count_is_twenty() {
    assert_eq!(HOUSE_COUNT, 20);
}

/// A fresh flasher: no count, not blushing, no player above zero.
#[test]
fn a_fresh_flasher_has_nothing_to_report() {
    let mut f = Flasher::new();
    assert_eq!(f.flash_count(), 0);
    assert!(!f.is_blushing());
    assert_eq!(f.flashing_flags(), 0);
    // And a tick on it changes nothing and reports false.
    assert!(!f.process(), "a flasher with no count reports false");
    assert!(!f.is_blushing());
    assert_eq!(f.flashing_flags(), 0);
}

/// `Process` walks the count down one tick at a time and reports true until it
/// reaches zero. The run length is therefore exactly the count.
#[test]
fn a_count_walks_down_to_zero() {
    for start in [1u32, 2, 3, 4, 5, 8] {
        let mut f = Flasher::new();
        f.set_flash_count(start);
        let mut ticks = 0;
        while f.process() {
            ticks += 1;
            assert!(ticks < 64, "the run must end");
        }
        assert_eq!(ticks, start, "the run is as long as the count");
        assert_eq!(f.flash_count(), 0, "and the count is exhausted");
    }
}

/// `IsBlushing` is set on the ticks where the count *after* the decrement is odd.
///
/// The shipped rule is `if (FlashCount & 0x01)` **after** `FlashCount--`, so a
/// count of 4 leaves it set on the first tick (3 is odd) and clear on the last
/// (0 is even). And because a complete run always ends on the decrement to zero,
/// the flag at the end of a run is *always* clear -- which is not what a
/// "parity of the starting count" reading would predict, and is why this test
/// walks the ticks rather than jumping to the end.
#[test]
fn blushing_follows_the_parity_of_the_count_after_the_decrement() {
    let mut f = Flasher::new();
    f.set_flash_count(4);
    let mut seen = Vec::new();
    while f.process() {
        seen.push(f.is_blushing());
    }
    // Tick 1 leaves 3 (odd -> set), tick 2 leaves 2 (clear), tick 3 leaves 1
    // (set), tick 4 leaves 0 (clear).
    assert_eq!(
        seen,
        vec![true, false, true, false],
        "and the last tick always clears it, because zero is even"
    );
    assert!(!f.is_blushing(), "so a complete run never ends blushing");

    // The same for a count of 1: one tick, which leaves zero.
    let mut one = Flasher::new();
    one.set_flash_count(1);
    assert!(one.process());
    assert!(!one.is_blushing());
    assert!(!one.process(), "and that was the last tick");
}

/// The per-player counts walk down on every tick, whether or not the total is
/// above zero. That is the shipped split, and it is the reason a flasher with no
/// total still has something to `Process`.
#[test]
fn per_player_counts_walk_down_whatever_the_total() {
    let mut f = Flasher::new();
    // Player 3's count, with no total at all.
    f.set_count_for(3, 2);
    assert_eq!(f.count_for(3), 2);
    assert_eq!(f.flashing_flags(), 1 << 3);

    // The first tick walks the player's count down and reports false, because
    // the total is zero.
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

/// `Get_Flashing_Flags` is one bit per player whose count is above zero, over all
/// of `HOUSE_COUNT` of them -- so the flags word is as wide as the count, not as
/// wide as the players that happen to be flashing.
#[test]
fn the_flags_word_is_one_bit_per_player() {
    let mut f = Flasher::new();
    for p in [0usize, 5, 7, 11, 19] {
        f.set_count_for(p, 1);
    }
    let want: u32 = (1 << 0) | (1 << 5) | (1 << 7) | (1 << 11) | (1 << 19);
    assert_eq!(f.flashing_flags(), want);
    // And every one of the twenty players has its own bit -- the last one
    // included, which is where a loop bound one short would show up.
    let mut all = Flasher::new();
    for p in 0..HOUSE_COUNT {
        all.set_count_for(p, 1);
    }
    assert_eq!(
        all.flashing_flags(),
        (1 << HOUSE_COUNT) - 1,
        "all twenty players produce all twenty bits"
    );

    // A tick clears them all.
    assert!(!all.process());
    assert_eq!(all.flashing_flags(), 0);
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
    assert_eq!(
        f.flashing_flags(),
        1 << 9,
        "and the player's flag is still set"
    );

    assert!(f.process(), "and again");
    assert_eq!(f.flash_count(), 0);
    assert_eq!(f.count_for(9), 3);

    assert!(!f.process(), "and now the total is exhausted");
    assert_eq!(f.count_for(9), 2, "but the player's count still walks");
    assert_eq!(f.flashing_flags(), 1 << 9);
}

/// `HOUSE_COUNT` bounds the array: an index outside it is not written. The
/// wrapper refuses rather than wrapping, which is what the object model's
/// fixed-size array would have done in the other direction.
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
    // And the in-range ones still work.
    f.set_count_for(HOUSE_COUNT - 1, 1);
    assert_eq!(f.count_for(HOUSE_COUNT - 1), 1);
}

/// The whole module, run end to end through the wrapper: a flasher set up the way
/// the game sets one, ticked to exhaustion, with the final state checked.
#[test]
fn a_full_run_ends_where_the_shipped_one_does() {
    let mut f = Flasher::new();
    f.set_flash_count(7);
    f.set_count_for(1, 7);
    f.set_count_for(4, 3);
    f.set_count_for(15, 2);

    let (final_count, final_flag) = run_to_the_end(&mut f);
    assert_eq!(final_count, 0, "the total is exhausted");
    assert_eq!(f.count_for(1), 0, "and every player's is too");
    assert_eq!(f.count_for(4), 0);
    assert_eq!(f.count_for(15), 0);
    assert_eq!(f.flashing_flags(), 0);
    // Seven ticks: the seventh decrements from 2 to 1, which is odd, so the flag
    // is set. The per-player counts run out at the same tick.
    assert!(!final_flag,
            "a complete run always ends on the decrement to zero, and zero is even, so the flag is clear");
}
