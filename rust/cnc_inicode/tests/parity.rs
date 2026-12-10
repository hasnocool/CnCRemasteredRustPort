//! Parity pins for `REDALERT/INICODE.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/inicode_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef TOFIX` (never defined by a
//! shipped build); the stub header defines it, per the assignment,
//! so the shipped body is what runs here. Stub arithmetic
//! (BigInt powmod over u64 limbs, djb2 SHAEngine, Add_CRC) is the
//! stub's own documented formulas, shared by both sides.

use cnc_inicode::*;
use std::ffi::c_char;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

const INI_TEXT: &str = "[Basic]\n\
Name=TestScen\n\
Intro=intro.vqa\n\
Brief=brief.vqa\n\
Win=win.vqa\n\
Lose=lose.vqa\n\
Action=act.vqa\n\
Theme=MyTheme\n\
Player=Greece\n\
ToCarryOver=1\n\
ToInherit=0\n\
CarryOverCap=500\n\
Percent=42\n\
[Briefing]\n\
1=First objective.\n\
2=Second objective.\n\
[DIGEST]\n\
A=0102\n";

fn reset() {
    record_reset();
}

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn script_common() {
    file_set(c"[Basic]\nName=TestScen\nIntro=intro.vqa\nBrief=brief.vqa\nWin=win.vqa\nLose=lose.vqa\nAction=act.vqa\nTheme=MyTheme\nPlayer=Greece\nToCarryOver=1\nToInherit=0\nCarryOverCap=500\nPercent=42\n[Briefing]\n1=First objective.\n2=Second objective.\n[DIGEST]\nA=0102\n".as_ptr());
    ini_version_set(0x1122_3344);
    theme_set(7);
    house_set(1); // HOUSE_GREECE
    house_credits_set(1, 1000, 2000);
    scen_set(0, 10000); // CarryOverMoney (never read from the INI)
    scen_set(1, 50); // CarryOverPercent preset
}

#[test]
fn digest_direct() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let text = "[Basic]\nName=Test\n[DIGEST]\nA=0102\nB=03040506\n";
        let mut buf = [0 as c_char; 4096];
        for (i, b) in text.bytes().enumerate() {
            buf[i] = b as c_char;
        }
        let mut digest = [0 as c_char; 20];
        get_scenario_digest(digest.as_mut_ptr(), buf.as_mut_ptr());

        // Hex walk joins "0102"+"03040506" -> bytes [01,02,03,04,05,06];
        // stub DERDecode reads count=01 then value 0x02; the digest is
        // 2^65537 mod 100000007 = 24937192 (0x17C82E8), little-endian
        // in the first 8 bytes, zero padding to 20.
        let mut want = [0u8; 20];
        want[..8].copy_from_slice(&24937192u64.to_le_bytes());
        let got: Vec<u8> = digest.iter().map(|&c| c as u8).collect();
        assert_eq!(&got[..], &want[..]);

        // Buffer truncated at "[DIGEST]".
        let end = buf.iter().position(|&c| c == 0).unwrap();
        let truncated: String = buf[..end].iter().map(|&c| c as u8 as char).collect();
        assert_eq!(truncated, "[Basic]\nName=Test\n");

        let rec = &*record_get();
        assert_eq!(rec.GetStringCalls, 3); // enumeration + A + B
    }
}

#[test]
fn digest_none() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut buf = [0 as c_char; 4096];
        for (i, b) in "[Basic]\nName=Test\n".bytes().enumerate() {
            buf[i] = b as c_char;
        }
        let mut digest = [0x55 as c_char; 20];
        get_scenario_digest(digest.as_mut_ptr(), buf.as_mut_ptr());
        // No entries: DER count 0 -> hash 0 -> powmod 0; buffer intact.
        assert!(digest.iter().all(|&c| c == 0));
        let end = buf.iter().position(|&c| c == 0).unwrap();
        let text: String = buf[..end].iter().map(|&c| c as u8 as char).collect();
        assert_eq!(text, "[Basic]\nName=Test\n");
        assert_eq!((*record_get()).GetStringCalls, 1); // enumeration only
    }
}

#[test]
fn full_conversion_normal() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        script_common();
        assert!(read_scenario_ini_write_inb(c"testscen".as_ptr() as *mut _, false));

        let rec = &*record_get();
        let snap = snapshot_values();
        // Scenario fields (snapshot slots 46..59).
        assert_eq!(snap[46], hash_str("intro.vqa"));
        assert_eq!(snap[47], hash_str("brief.vqa"));
        assert_eq!(snap[48], hash_str("win.vqa"));
        assert_eq!(snap[49], hash_str("lose.vqa"));
        assert_eq!(snap[50], hash_str("act.vqa"));
        assert_eq!(snap[51], hash_str("First objective. Second objective. "));
        assert_eq!(snap[52], 7); // TransitTheme (scripted Theme value)
        assert_eq!(snap[53], 1); // PlayerHouse (scripted HOUSE_GREECE)
        // CarryOverPercent = Cardinal_To_Fixed(100, 50) = (50<<8)/100.
        assert_eq!(snap[54], 128);
        assert_eq!(snap[55], 10000); // CarryOverMoney preset, untouched
        assert_eq!(snap[56], 500); // CarryOverCap from INI
        assert_eq!(snap[57], 42); // Percent from INI
        assert_eq!(snap[58], 1); // IsToCarryOver
        assert_eq!(snap[59], 0); // IsToInherit
        assert_eq!(snap[60], 0); // Session GAME_NORMAL

        // Player house: carryover = Fixed_To_Cardinal(10000,128)=5000,
        // capped at 500*100 (not binding); credits 1000+5000, initial
        // 2000+5000, IsHuman latched.
        assert_eq!(snap[61], 0); // PlayerPtr non-null
        assert_eq!(snap[62], 1);
        assert_eq!(snap[63], 6000);
        assert_eq!(snap[64], 7000);
        assert_eq!(snap[43], 1); // PlayerHouseIdx

        // Digest mismatch (stub SHA of the truncated text differs from
        // the RSA digest) raises the scenario-error message box once.
        assert_eq!(rec.MessageBoxCalls, 1);
        assert_eq!(rec.LastMsg1, 9001); // TXT_SCENARIO_ERROR
        assert_eq!(rec.LastMsg2, 9002); // TXT_OK

        // CRC over the truncated text with the stub Add_CRC.
        assert_eq!(snap[21], 18260935071938956058u64 as i64);
        assert_eq!(rec.CRCCalls, 227); // strlen of the truncated INI text

        // Recorder tallies.
        assert_eq!(rec.GetStringCalls, 13);
        assert_eq!(rec.GetIntCalls, 4);
        assert!(rec.ReadINICalls.iter().all(|&n| n == 1));
        assert_eq!(rec.CallBackCalls, 14);
        assert_eq!(rec.AssignHousesCalls, 0);
        assert_eq!(rec.FileReadCalls, 1);
        assert_eq!(rec.FileWriteCalls, 2); // version header + binary image
        assert_eq!(rec.FileOpenCalls, 1);
        assert_eq!(rec.FileCacheCalls, 1);
        assert_eq!(rec.SetNameCalls, 1);
        assert_eq!(rec.FileCloseCalls, 1);
        assert_eq!(rec.AllocCalls, 1);
        assert_eq!(rec.MapBinaryCalls, 0);
        // Written: 8-byte version + (4-byte len + 48 string bytes + 12 num bytes).
        assert_eq!(rec.WrittenLen, 72);
        assert_eq!(snap[28], hash_str("testscen.INB"));
    }
}

#[test]
fn full_conversion_non_normal() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        script_common();
        scen_set(4, 1); // Session.Type != GAME_NORMAL
        assert!(read_scenario_ini_write_inb(c"testscen".as_ptr() as *mut _, false));
        let snap = snapshot_values();
        assert_eq!((*record_get()).AssignHousesCalls, 1);
        assert_eq!(snap[61], 1); // PlayerPtr stays null
        assert_eq!(snap[54], 50); // CarryOverPercent not converted
        assert_eq!(snap[60], 1);
    }
}

#[test]
fn fresh_binary_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        // fresh + map binary missing: early false after Map.Read_INI.
        reset();
        script_common();
        map_binary_set(0);
        assert!(!read_scenario_ini_write_inb(c"testscen".as_ptr() as *mut _, true));
        let rec = &*record_get();
        assert_eq!(rec.MapBinaryCalls, 1);
        assert_eq!(rec.ReadINICalls[3], 1); // Map
        assert_eq!(rec.ReadINICalls[4], 0); // Terrain not reached
        assert_eq!(rec.CallBackCalls, 4); // house, team, trigger, map (return precedes the next)
        assert_eq!(rec.WrittenLen, 8); // version header only
        assert_eq!(rec.FileWriteCalls, 1);

        // fresh + map binary present: full run.
        reset();
        script_common();
        map_binary_set(1);
        assert!(read_scenario_ini_write_inb(c"testscen".as_ptr() as *mut _, true));
        assert_eq!((*record_get()).MapBinaryCalls, 1);
        assert_eq!((*record_get()).CallBackCalls, 14);
        assert_eq!((*record_get()).WrittenLen, 72);
    }
}

#[test]
fn bin_length_failure() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        script_common();
        bin_length_fail_set(1);
        assert!(read_scenario_ini_write_inb(c"testscen".as_ptr() as *mut _, false));
        let rec = &*record_get();
        assert_eq!(rec.WrittenLen, 8); // header only; image write skipped
        assert_eq!(rec.FileWriteCalls, 1);
        assert_eq!(rec.CallBackCalls, 14);
    }
}
