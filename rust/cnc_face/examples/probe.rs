use cnc_face::{desired_facing256, desired_facing8};
fn main() {
    let cases = [
        (-2, 0, -3, -3),
        (-2, 1, -3, -3),
        (-2, 1, -3, -2),
        (0, 0, 10, 10),
    ];
    for (x1, y1, x2, y2) in cases {
        println!(
            "({},{})->({},{}) F8={} F256={}",
            x1,
            y1,
            x2,
            y2,
            desired_facing8(x1, y1, x2, y2),
            desired_facing256(x1, y1, x2, y2)
        );
    }
}
