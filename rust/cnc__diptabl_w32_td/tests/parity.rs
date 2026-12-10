use cnc__diptabl_w32_td::*;
use std::ffi::c_char;

fn bytes<const N: usize>(arr: &[c_char; N]) -> Vec<u8> {
    arr.iter().map(|c| *c as u8).collect()
}

#[test]
fn common_is_shipped_letter_order() {
    assert_eq!(bytes(common()), b" etainosrlhcdupm".to_vec());
}

#[test]
fn dipthong_rows_are_shipped() {
    let d = dipthong();
    let row = |i: usize| -> Vec<u8> { d[i].iter().map(|c| *c as u8).collect() };
    assert_eq!(row(0), b"tasio wb".to_vec());
    assert_eq!(row(1), b" rnsdalm".to_vec());
    assert_eq!(row(7), b" tep.ica".to_vec());
    assert_eq!(row(12), b" eiu,.oa".to_vec());
    assert_eq!(row(15), b"eaoip bm".to_vec());
}
