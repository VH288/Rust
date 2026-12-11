use rust_unit_20_explicit::page_range;

fn main() {
    let len = 4;
    let offset = 2;
    let limit = usize::MAX;
    let range = page_range(len, offset, limit);
    println!("{range:?}");
}
