enum Availability {
    Available,
    CheckedOut { borrower: String },
}

struct Book {
    availability: Availability,
}

impl Book {
    fn new() -> Self {
        Self {
            availability: Availability::Available,
        }
    }

    fn checkout(&mut self, borrower: &str) -> bool {
        match &self.availability {
            Availability::Available => {
                self.availability = Availability::CheckedOut {
                    borrower: borrower.to_owned(),
                };
                true
            }
            Availability::CheckedOut { .. } => false,
        }
    }

    fn return_book(&mut self) {
        self.availability = Availability::Available;
    }

    fn borrower(&self) -> Option<&str> {
        match &self.availability {
            Availability::Available => None,
            Availability::CheckedOut { borrower } => Some(borrower.as_str()),
        }
    }
}

fn main() {
    let mut book = Book::new();
    println!("available: {:?}", book.borrower());

    book.checkout("Ada");
    println!("checked out: {:?}", book.borrower());

    book.return_book();
    println!("available: {:?}", book.borrower());
}
