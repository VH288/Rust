fn main() {
    for number in -1..=1 {
        println!("{}", classify(number));
    }
}

fn classify(value: i32) -> &'static str {
    if value > 0 {
        return "positive";
    } else if value == 0 {
        return "zero";
    } else {
        return "negative";
    }
}
