enum Expression {
    Number(i32),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

impl Expression {
    fn evaluate(&self) -> i32 {
        match self {
            Self::Number(value) => *value,
            Self::Add(left, right) => left.evaluate() + right.evaluate(),
            Self::Multiply(left, right) => left.evaluate() * right.evaluate(),
        }
    }
}

fn main() {
    use Expression::{Add, Multiply, Number};

    let expression = Multiply(
        Box::new(Add(Box::new(Number(2)), Box::new(Number(3)))),
        Box::new(Number(4)),
    );
    println!("{}", expression.evaluate());
}
