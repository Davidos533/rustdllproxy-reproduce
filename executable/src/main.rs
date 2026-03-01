#[link(name = "library")]
unsafe extern "C" {
    fn add(left: u64, right: u64) -> u64;
}

fn main() {
    let r = unsafe { add(2, 2) };

    println!("{}", r);
}
