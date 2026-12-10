use cnc_keyboard_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

const VK_SHIFT: i32 = 0x10;
const VK_CAPITAL: i32 = 0x14;
const VK_LBUTTON: u32 = 0x01;
const SHIFT_BIT: i32 = 0x100;
const VK_BIT: i32 = 0x1000;
const RLS_BIT: i32 = 0x800;

#[test]
fn ctor_builds_identity_remap_and_sets_global() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    // VkKeyScan stub is identity: printable lp maps to itself.
    assert_eq!(vk_remap(k, 65), 65);
    assert_eq!(vk_remap(k, 97), 97);
    assert_eq!(vk_remap(k, 0), 0);
    // _Kbd global free functions see the new keyboard.
    assert_eq!(check_key(), 0);
    assert_eq!(kbd_put(k, 97), 1);
    assert_eq!(check_key(), 97);
    clear_key_buffer();
    assert_eq!(check_key(), 0);
}

#[test]
fn put_check_get_roundtrip_ascii() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    assert_eq!(kbd_check(k), 0);
    assert_eq!(kbd_put(k, 97), 1);
    assert_eq!(kbd_check(k), 97);
    assert_eq!(kbd_get(k), 97);
    assert_eq!(kbd_check(k), 0);
}

#[test]
fn put_key_message_modifier_bits() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    // No modifiers: AsciiRemap[97] populated by ctor scan, so no VK bit.
    assert_eq!(kbd_put_key_message(k, 97, 0, 0), 1);
    assert_eq!(kbd_check(k), 97);
    assert_eq!(kbd_get(k), 97);
    // Shift held: SHIFT bit, AsciiRemap[97|SHIFT] empty so VK bit too.
    set_key_state(VK_SHIFT, -32768);
    assert_eq!(kbd_put_key_message(k, 97, 0, 0), 1);
    assert_eq!(kbd_check(k), 97 | SHIFT_BIT | VK_BIT);
    assert_eq!(kbd_get(k), 97 | SHIFT_BIT | VK_BIT);
    set_key_state(VK_SHIFT, 0);
    // Caps lock affects uppercase keys (ToggleKeys['A']==1).
    set_key_state(VK_CAPITAL, 1);
    assert_eq!(kbd_put_key_message(k, 65, 0, 0), 1);
    assert_eq!(kbd_check(k), 65 | SHIFT_BIT | VK_BIT);
    kbd_clear(k);
    set_key_state(VK_CAPITAL, 0);
    // Release + double bits.
    assert_eq!(kbd_put_key_message(k, 97, 1, 1), 1);
    assert_eq!(kbd_check(k), 97 | RLS_BIT | 0x2000);
}

#[test]
fn mouse_key_message_consumes_coordinates() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    assert_eq!(kbd_is_mouse_key(k, VK_LBUTTON as i32), 1);
    assert_eq!(kbd_is_mouse_key(k, 97), 0);
    assert_eq!(kbd_put_key_message(k, VK_LBUTTON, 0, 0), 1);
    assert_eq!(kbd_put(k, 10), 1);
    assert_eq!(kbd_put(k, 20), 1);
    assert_eq!(kbd_get(k), (VK_LBUTTON as i32) | VK_BIT);
    assert_eq!(mouse_qx(k), 10);
    assert_eq!(mouse_qy(k), 20);
}

#[test]
fn down_split_to_ascii_and_conversions() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    set_async_key_state(0x41, -32768);
    assert_eq!(kbd_down(k, 0x41), -32768);
    assert_eq!(key_down(0x41), -32768);
    assert_eq!(kbd_down(k, 0x42), 0);
    // Split unpacks meta bits.
    let mut key = 97 | SHIFT_BIT | 0x200 | RLS_BIT | 0x2000;
    let (mut shift, mut ctrl, mut alt, mut rls, mut dbl) = (0, 0, 0, 0, 0);
    kbd_split(
        k, &mut key, &mut shift, &mut ctrl, &mut alt, &mut rls, &mut dbl,
    );
    assert_eq!((key, shift, ctrl, alt, rls, dbl), (97, 1, 1, 0, 1, 1));
    // To_ASCII shipped quirk: constant bit test is always true for nonzero.
    assert_eq!(kbd_to_ascii(k, 65), 0);
    assert_eq!(kbd_to_ascii(k, 0), 0);
    // KN_To_KA: numpad VK -> KA_0-based digit; release -> KA_NONE.
    assert_eq!(kn_to_ka(0x1000 | 0x60), 48);
    assert_eq!(kn_to_ka(RLS_BIT | 97), 0);
    assert_eq!(kn_to_ka(97 | SHIFT_BIT), 65);
    // KN_To_VK via ctor VKRemap (identity scan).
    assert_eq!(kn_to_vk(97), 97);
    assert_eq!(kn_to_vk(RLS_BIT | 97), 0);
}

#[test]
fn key_num_lowercases_uppercase_with_shift() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    assert_eq!(kbd_put(k, 65), 1);
    assert_eq!(check_key_num(), 97 | SHIFT_BIT);
    assert_eq!(get_key_num(), 97 | SHIFT_BIT);
    assert_eq!(check_key(), 0);
}

#[test]
fn message_loop_noop_and_handler_noop() {
    let _g = lock();
    reset_key_state();
    let k = new_keyboard();
    message_loop();
    assert_eq!(peek_count(), 1);
    // Shipped Message_Handler returns immediately (#if(0) switch).
    kbd_message_handler(k, std::ptr::null_mut(), 0x0100, 97, 0);
    assert_eq!(kbd_check(k), 0);
}
