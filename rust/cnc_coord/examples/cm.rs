use cnc_coord::*;
fn main() {
    for (x, d) in [
        (100u16, 10u16),
        (100, 11),
        (100, 256),
        (128, 256),
        (100, 0),
        (100, 22),
    ] {
        let s = coord(x, 100);
        let m = coord_move(s, DIR_E, d);
        println!(
            "coord_move(coord({},100), E, {}) -> xlepton {} (delta {})",
            x,
            d,
            coord_x(m),
            coord_x(m) as i32 - x as i32
        );
    }
    for f in [0u8, 32, 64, 96, 128, 160, 192, 224] {
        let s = coord(0x800, 0x800);
        let m = coord_move(s, f.into(), 256);
        println!(
            "dir {:3} -> xlepton {} ylepton {}",
            f,
            coord_x(m),
            coord_y(m)
        );
    }
}
