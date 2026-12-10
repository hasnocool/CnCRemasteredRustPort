use cnc_coord::*;

fn main() {
    // The shipped arithmetic, read off it so the tests' expectations are the
    // measured ones rather than the guessed ones.
    for (p, d) in [
        (64i16, 128i16),
        (-32768, -128),
        (-32768, 1),
        (16384, 16384),
        (-1, -1),
        (0, 0),
        (1, 1),
        (0, -1),
        (100, 100),
        (7, 3),
        (3, 7),
    ] {
        println!(
            "calcx({:6},{:6}) = {:6}   calcy = {:6}",
            p,
            d,
            calcx(p, d),
            calcy(p, d)
        );
    }
    println!();
    for (x, y) in [(0u32, 0u32), (256, 0), (0, 256), (17, 51), (4095, 4095)] {
        let c = coord(x as u16, y as u16);
        println!(
            "coord({:5},{:5}) = {:#010x} -> xcell {} ycell {} xlepton {} ylepton {} cell {}",
            x,
            y,
            c,
            coord_x_cell(c),
            coord_y_cell(c),
            coord_x_lepton(c),
            coord_y_lepton(c),
            coord_cell(c)
        );
    }
    println!();
    for (x, y) in [(0i32, 0), (1, 0), (0, 1), (127, 127), (200, 100)] {
        println!("XY_Cell({},{}) = {}", x, y, cell(x, y));
    }
    println!();
    for (a, b) in [(0u32, 0u32), (256, 0), (0, 256), (100, 200), (4096, 0)] {
        let c1 = coord(a as u16, 0);
        let c2 = coord(0, b as u16);
        println!(
            "distance(coord({},0), coord(0,{})) = {}",
            a,
            b,
            distance(c1, c2)
        );
    }
    println!();
    let pairs: [(i32, i32, i32, i32); 9] = [
        (0, 0, 0, 10),
        (0, 0, 10, 0),
        (0, 0, 10, 10),
        (0, 0, -10, 10),
        (0, 0, 10, -10),
        (0, 0, 5, 10),
        (0, 0, 10, 5),
        (0, 0, 3, 7),
        (0, 0, 7, 3),
    ];
    for (x1, y1, x2, y2) in pairs {
        let a = coord(x1 as u16, y1 as u16);
        let b = coord(x2 as u16, y2 as u16);
        println!(
            "direction(({},{}),({},{})) = {}",
            x1,
            y1,
            x2,
            y2,
            direction(a, b) as i32
        );
    }
    println!();
    for f in [0u32, 32, 64, 96, 128, 160, 192, 224] {
        let start = coord(128, 128);
        let moved = coord_move(start, f as DirType, 256);
        println!(
            "coord_move(coord(128,128), dir {}, 256) -> xcell {} ycell {}",
            f,
            coord_x_cell(moved),
            coord_y_cell(moved)
        );
    }
    println!();
    for f in [0u32, 32, 64, 96, 128, 160, 192, 224] {
        let mut x = 10i16;
        let mut y = 10i16;
        move_point(&mut x, &mut y, f as DirType, 100);
        println!("Move_Point(10,10, dir {}, 100) -> {},{}", f, x, y);
    }
    println!();
    for f in [0u32, 32, 64, 96, 128, 160, 192, 224] {
        let mut x = 10i16;
        let mut y = 10i16;
        normal_move_point(&mut x, &mut y, f as DirType, 100);
        println!("Normal_Move_Point(10,10, dir {}, 100) -> {},{}", f, x, y);
    }
    println!();
    for size in [1i32, 12, 24, 47, 48, 96] {
        let c = coord(256 + 100, 256 + 100);
        let l = coord_spillage_list(c, size);
        println!(
            "spillage(coord(356,356), {:3}) = {} entries {:?}",
            size,
            l.len(),
            l
        );
    }
    println!();
    for (w, h) in [(1i32, 1), (1, 5), (5, 5), (10, 10), (20, 20)] {
        let c = coord(300, 300);
        let r = TRect_unsigned_short_ {
            X: 300,
            Y: 300,
            Width: w as u16,
            Height: h as u16,
        };
        let l = coord_spillage_list_rect(c, &r, true);
        println!(
            "spillage_rect(coord(300,300), {}x{}) = {} entries {:?}",
            w,
            h,
            l.len(),
            l
        );
    }
}
