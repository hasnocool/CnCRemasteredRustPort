fn main() {
    use cnc_coord::*;
    println!(
        "LEPTON_COMPOSITE = {}",
        std::mem::size_of::<LEPTON_COMPOSITE>()
    );
    println!(
        "COORD_COMPOSITE  = {}",
        std::mem::size_of::<COORD_COMPOSITE>()
    );
    println!(
        "CELL_COMPOSITE   = {}",
        std::mem::size_of::<CELL_COMPOSITE>()
    );
    println!("anon_1           = {}", std::mem::size_of::<anon_1>());
    println!("anon_2           = {}", std::mem::size_of::<anon_2>());
}
