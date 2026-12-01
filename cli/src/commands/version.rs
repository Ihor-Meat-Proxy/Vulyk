//! `vulyk version`

pub fn run() {
    println!("vulyk {}", env!("CARGO_PKG_VERSION"));
}
