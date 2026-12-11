// Box memiliki anak di heap, tetapi ukuran Box tetap. Karena itu, tipe
// Expression bisa memuat anak bertipe Expression tanpa berukuran tak terhingga.
enum Expression {
    Number(i32),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

impl Expression {
    // Evaluasi meminjam pohon; kepemilikan anak tetap pada simpul induknya.
    fn evaluate(&self) -> i32 {
        match self {
            Self::Number(value) => *value,
            Self::Add(left, right) => {
                let left_value = left.evaluate();
                let right_value = right.evaluate();
                left_value + right_value
            }
            Self::Multiply(left, right) => {
                let left_value = left.evaluate();
                let right_value = right.evaluate();
                left_value * right_value
            }
        }
    }
}

fn main() {
    use Expression::{Add, Multiply, Number};

    let first_addend = Box::new(Number(2));
    let second_addend = Box::new(Number(3));
    let sum = Box::new(Add(first_addend, second_addend));
    let multiplier = Box::new(Number(4));
    let expression = Multiply(sum, multiplier);

    let result = expression.evaluate();
    println!("{result}");
}
