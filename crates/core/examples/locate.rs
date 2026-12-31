use b_astro_core::{locate, Longitude};

/// Usage: Cargo run -p b_astro_core --example locate -- 45 30 0
fn main() {
    let args: Vec<u32> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("use whole numbers"))
        .collect();

    let [d, m, s] = args[..] else {
        eprintln!("give degrees minutes seconds");
        return;
    };
    println!("{:#?}", locate(Longitude::from_dms(d, m, s)));
}
