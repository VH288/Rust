fn main() {
    let threshold = 4;
    let at_least_threshold = |&value: &i32| value >= threshold;
    let kept: Vec<_> = [1, 4, 7].into_iter().filter(at_least_threshold).collect();

    println!("{kept:?}");
}
