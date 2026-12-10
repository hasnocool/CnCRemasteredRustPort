use cnc_coord::*;
use cnc_fly::*;
fn main() {
    let mut f = Fly::new();
    f.fly_speed(128, 18);
    println!("speed={} accum={}", f.get_speed() as i32, f.speed_accum());
    let mut c = coord(100, 100);
    for i in 0..3 {
        let before = c;
        let imp = f.physics(&mut c, DIR_E) as i32;
        println!(
            "frame {} impact={} xlepton {} (delta {}) accum={}",
            i,
            imp,
            coord_x(c),
            coord_x(c) as i32 - coord_x(before) as i32,
            f.speed_accum()
        );
    }
    // And the div the unit uses.
    let r = div(18, 256 / 24);
    println!("div(18, 10) = {} rem {}", r.quot, r.rem);
}
