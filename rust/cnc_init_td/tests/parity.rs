//! Parity pins against the shipped TD unit (see
//! `cpp/harness/init_td_diff.cpp` for the full differential sweep).
//! One sequential test: the closure globals are process-wide.

use cnc_init_td::*;

#[test]
fn init_parity() {
    // Shipped pin: Obfuscate("FROMINSTALL") == PARM_INSTALL (TD DEFINES.H).
    assert_eq!(obfuscate("FROMINSTALL") as u32, 0xD95C_68A2);
    assert_eq!(obfuscate(""), obfuscate(""));
    assert_ne!(obfuscate("HELLO"), obfuscate("WORLD"));
    // Cheat-code pins (TD DEFINES.H PARM_EASY/PARM_HARD).
    assert_eq!(obfuscate("EASY") as u32, 0x59E9_75CE);
    assert_eq!(obfuscate("HARD") as u32, 0xACFE_9D13);
    // CRC of the empty buffer is the initial accumulator.
    assert_eq!(calculate_crc(&[]), 0);
    assert_eq!(calculate_crc(b"ABC"), calculate_crc(b"ABC"));
    assert_ne!(calculate_crc(b"ABC"), calculate_crc(b"ABD"));

    stub_reset();
    // -480 sets ScreenHeight (WIN32 path in Parse_Command_Line).
    let args: Vec<String> = vec!["CNC95.EXE".into(), "-480".into()];
    assert!(parse_command_line(&args));
    assert_eq!(unsafe { *ScreenHeight_40_get() }, 480);

    // -X? is an invalid switch: parse fails.
    let args: Vec<String> = vec!["CNC95.EXE".into(), "-X?".into()];
    assert!(!parse_command_line(&args));
}
