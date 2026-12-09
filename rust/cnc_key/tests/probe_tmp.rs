use cnc_key::*;
fn main() {
    let mut k = WWKeyboardClass::default();
    let mut out = Vec::new();
    out.push(format!("fresh room={} empty={} full={} peek={} fetch={} room_after={}", k.room(), k.is_buffer_empty(), k.is_buffer_full(), k.peek(), k.fetch(), k.room()));
    for i in 0..255u16 { assert!(k.put(i)); }
    out.push(format!("after255 room={} full={} put_256th={}", k.room(), k.is_buffer_full(), k.put(999)));
    let mut k = WWKeyboardClass::default();
    for i in 0..5u16 { k.put(i+10); }
    out.push(format!("peek={} fetch={} peek_after={}", k.peek(), k.fetch(), k.peek()));
    let mut k = WWKeyboardClass::default();
    out.push(format!("ascii RLS={:?} plain={:?}", k.to_ascii(0x800|0x41), k.to_ascii(0x41)));
    out.push(format!("down={}", k.down(0x41)));
    let mut k = WWKeyboardClass::default();
    k.put_key_message(0x41, true);
    out.push(format!("put_key_message release={:#x}", k.peek()));
    let mut k = WWKeyboardClass::default();
    out.push(format!("handler keydown={} keyup={} other={} then_peek={:#x}", k.message_handler(std::ptr::null_mut(), 0x100, 0x41, 0), k.message_handler(std::ptr::null_mut(), 0x101, 0x41, 0), k.message_handler(std::ptr::null_mut(), 0x999, 0, 0), k.peek()));
    std::fs::write("/tmp/probe_key.out", out.join("
")+"
").unwrap();
}
