fn main() {
    let values = [1, 2, 3, 4];

    let mut doubled_by_loop = Vec::new();
    for &value in &values {
        if value % 2 == 0 {
            doubled_by_loop.push(value * 2);
        }
    }

    let doubled_by_iterator: Vec<_> = values
        .into_iter()
        .filter(|&value| value % 2 == 0)
        .map(|value| value * 2)
        .collect();

    println!("loop: {doubled_by_loop:?}");
    println!("iterator: {doubled_by_iterator:?}");
}
