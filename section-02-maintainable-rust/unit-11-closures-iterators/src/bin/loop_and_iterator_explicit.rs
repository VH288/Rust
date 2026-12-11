fn main() {
    let values = [1, 2, 3, 4];

    let mut doubled_by_loop = Vec::new();
    for value_ref in &values {
        let value = *value_ref;
        if value % 2 == 0 {
            let doubled_value = value * 2;
            doubled_by_loop.push(doubled_value);
        }
    }

    // filter meminjam nilai untuk memeriksanya; map menerima nilai yang lolos.
    // Kedua tahap berjalan saat collect mengisi vektor hasil.
    let input_values = values.into_iter();
    let even_values = input_values.filter(|value_ref: &i32| {
        let value = *value_ref;
        value % 2 == 0
    });
    let doubled_values = even_values.map(|value| value * 2);
    let doubled_by_iterator = doubled_values.collect::<Vec<i32>>();

    println!("loop: {doubled_by_loop:?}");
    println!("iterator: {doubled_by_iterator:?}");
}
