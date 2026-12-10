//! The Westwood Online string table from `REDALERT/WOLSTRNG.CPP`, checked
//! against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the shipped "function" is the `#ifdef ENGLISH` arm of `WOLSTRNG.CPP`, and the
//! differential harness (`cpp/harness/wolstrng_diff.cpp`) compares all 187
//! entries against it by index, name, bytes and declared length.
//!
//! Three of my own first readings were wrong, and the measured answers are what
//! is pinned:
//!
//! * `TXT_WOL_DOWNLOADBYTES` carries **seven** `%` characters — three `%i`
//!   markers and the four of `(%i%%%%)` — so it is 37 bytes, not the 33 a first
//!   count of the visible text gave.
//! * `TXT_WOL_USERLIST` is `"Users   %i"`, **three** spaces after `Users`, not
//!   one. It is a column header.
//! * the tooltip strings carry their **leading and trailing spaces**; they are
//!   drawn inset, so `" Ban user(s) from channel "` is the message and the spaces
//!   are not padding the harness may trim.

use cnc_wolstrng::{lookup, table, text, Entry};

/// The shipped build defines `ENGLISH`, so the table is the English arm: 187
/// entries, and `TXT_WOL_CONNECT` is the English button.
#[test]
fn the_shipped_language_is_english_with_187_entries() {
    assert_eq!(
        table().len(),
        187,
        "the shipped English arm has 187 entries"
    );
    assert_eq!(
        text("TXT_WOL_CONNECT"),
        Some(&b"Connect"[..]),
        "ENGLISH, not GERMAN's \"Verbinden\" or French \"Se connecter\""
    );
    assert_ne!(text("TXT_WOL_CONNECT"), Some(&b"Verbinden"[..]));
}

/// A lookup is by the whole shipped identifier, and an unknown name answers
/// `None` rather than a placeholder.
#[test]
fn lookup_is_exact_and_unknown_names_answer_none() {
    assert_eq!(
        lookup("TXT_WOL_CONNECT").map(|e| e.text),
        Some(&b"Connect"[..])
    );
    assert!(lookup("TXT_WOL_CONNECT ").is_none(), "not a prefix match");
    assert!(lookup("TXT_WOL_CONNEC").is_none());
    assert!(
        lookup("connect").is_none(),
        "identifiers are case-sensitive"
    );
    assert!(lookup("").is_none());
    // `TXT_WOL_PAGE` and `TXT_WOL_PAGE_OFF` are two entries, and the shorter is
    // not a prefix of the longer.
    assert_eq!(text("TXT_WOL_PAGE"), Some(&b"Page"[..]));
    assert_eq!(
        text("TXT_WOL_PAGE_OFF"),
        Some(&b"The specified user has disabled page capability."[..])
    );
}

/// No two entries share a name, and every name in the table is reachable by
/// `lookup`.
#[test]
fn every_name_is_unique_and_reachable() {
    let entries = table();
    for (index, entry) in entries.iter().enumerate() {
        assert!(lookup(entry.name).is_some(), "{entry:?} at {index}");
        assert_eq!(
            entries.iter().filter(|e| e.name == entry.name).count(),
            1,
            "{} repeats",
            entry.name
        );
    }
}

/// The two format edges a first reading gets wrong.
#[test]
fn the_download_byte_count_and_the_user_list_are_the_shipped_spellings() {
    let bytes = text("TXT_WOL_DOWNLOADBYTES").expect("the download byte count");
    assert_eq!(bytes, b"Received %i bytes out of %i. (%i%%%%)");
    assert_eq!(bytes.len(), 37, "three %i markers and four % characters");
    assert_eq!(
        bytes.iter().filter(|b| **b == b'%').count(),
        7,
        "measured: seven percent characters"
    );
    assert_eq!(
        text("TXT_WOL_USERLIST"),
        Some(&b"Users   %i"[..]),
        "three spaces after Users, measured"
    );
}

/// The tooltips keep their leading and trailing spaces.
#[test]
fn the_tooltips_keep_their_inset_spaces() {
    assert_eq!(
        text("TXT_WOL_TTIP_BAN"),
        Some(&b" Ban user(s) from channel "[..])
    );
    assert_eq!(
        text("TXT_WOL_TTIP_REDALERT"),
        Some(&b"Red Alert"[..]),
        "not every tooltip is inset"
    );
    assert_eq!(
        text("TXT_WOL_TTIP_LEAVE"),
        Some(&b" Leave the channel you are in "[..])
    );
}

/// The entries whose text is entirely punctuation or a placeholder.
#[test]
fn the_short_entries_are_not_truncated() {
    assert_eq!(text("TXT_WOL_CHANNEL_TOP"), Some(&b".. <back to top>"[..]));
    assert_eq!(
        text("TXT_WOL_CHANNEL_BACK"),
        Some(&b".. <back>"[..]),
        "the shorter back entry, not a prefix of the top one"
    );
    assert_eq!(text("TXT_WOL_PRIVATE"), Some(&b"<private>"[..]));
    assert_eq!(
        text("TXT_WOL_CANCELMEANSFORFEIT"),
        Some(&b" (AND FORFEIT THE GAME)"[..]),
        "the shipped capitals and the leading space"
    );
    assert_eq!(
        text("TXT_WOL_CHANNELLISTLOADING"),
        Some(&b"...downloading..."[..])
    );
}

/// The pass-through edge: an entry is a `&'static [u8]`, so the bytes are the
/// shipped ones without a locale conversion or an escaping step.
#[test]
fn an_entry_is_the_shipped_bytes_without_its_nul() {
    let entry: &Entry = lookup("TXT_WOL_YOUJOINEDGAME").expect("the joined game");
    assert_eq!(entry.text, b"You have joined %s's game.");
    assert!(!entry.text.ends_with(&[0]), "the terminator is trimmed");
    for entry in table() {
        assert!(!entry.text.ends_with(&[0]), "{} keeps its NUL", entry.name);
    }
}

/// Every entry sits in the source's order, not the header's: `TXT_WOL_CONNECT`
/// is the third definition, `TXT_WOL_TOPLEVELTITLE` the twenty-first.
#[test]
fn the_table_is_in_the_sources_order() {
    let names: Vec<&str> = table().iter().map(|entry| entry.name).collect();
    assert_eq!(names[0], "TXT_WOL_INTERNETBUTTON");
    assert_eq!(names[2], "TXT_WOL_CONNECT");
    assert_eq!(
        names[20], "TXT_WOL_TOPLEVELTITLE",
        "defined early and declared late"
    );
    assert_eq!(names[186], "TXT_WOL_PRIVATE");
    assert_eq!(names.len(), 187);
}
