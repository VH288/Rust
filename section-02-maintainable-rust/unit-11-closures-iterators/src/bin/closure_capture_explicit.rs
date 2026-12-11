fn main() {
    let values = [1, 4, 7];
    let threshold: i32 = 4;

    // Closure meminjam threshold karena perbandingan hanya membacanya.
    let at_least_threshold = |value: &i32| *value >= threshold;
    let input_values = values.into_iter();
    let filtered_values = input_values.filter(at_least_threshold);
    let kept_values = filtered_values.collect::<Vec<i32>>();

    println!("{kept_values:?}");
}
