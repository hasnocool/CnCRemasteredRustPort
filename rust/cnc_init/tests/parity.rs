//! Parity pins against the shipped unit (see `cpp/harness/init_diff.cpp`
//! for the full differential sweep). One sequential test: the closure
//! globals are process-wide.

use cnc_init::*;

#[test]
fn init_parity() {
    // Shipped pin: Obfuscate("FROMINSTALL") == PARM_INSTALL (DEFINES.H).
    assert_eq!(obfuscate("FROMINSTALL") as u32, 0xD95C_68A2);
    assert_eq!(obfuscate(""), obfuscate(""));
    assert_ne!(obfuscate("HELLO"), obfuscate("WORLD"));
    // CRC of the empty buffer is the initial accumulator.
    assert_eq!(calculate_crc(&[]), 0);

    stub_reset();
    // -480 sets ScreenHeight (WIN32 path in Parse_Command_Line).
    let args: Vec<String> = vec!["RA95.EXE".into(), "-480".into()];
    assert!(parse_command_line(&args));
    assert_eq!(unsafe { *ScreenHeight_38_get() }, 480);

    // -X? is an invalid switch: parse fails.
    let args: Vec<String> = vec!["RA95.EXE".into(), "-X?".into()];
    assert!(!parse_command_line(&args));

    // DVD helpers: no registry key installed in the stub by default.
    assert!(!is_dvd_installed());
    assert!(!determine_using_dvd());
    assert!(!using_dvd());
}
