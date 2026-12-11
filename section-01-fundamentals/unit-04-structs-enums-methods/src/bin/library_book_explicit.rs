enum Availability {
    Available,
    CheckedOut { borrower: String },
}

struct Book {
    availability: Availability,
}

impl Book {
    fn new() -> Self {
        let initial_availability = Availability::Available;
        Self {
            availability: initial_availability,
        }
    }

    fn checkout(&mut self, borrower: &str) -> bool {
        match &self.availability {
            Availability::Available => {
                // Buku menyimpan namanya sendiri agar tidak bergantung pada umur pinjaman `borrower`.
                let owned_borrower_name: String = borrower.to_owned();
                self.availability = Availability::CheckedOut {
                    borrower: owned_borrower_name,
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
            Availability::CheckedOut { borrower } => {
                // Pemanggil meminjam nama yang tersimpan tanpa menyalinnya.
                let borrower_name: &str = borrower.as_str();
                Some(borrower_name)
            }
        }
    }
}

fn main() {
    let mut book = Book::new();
    let initial_borrower = book.borrower();
    println!("available: {:?}", initial_borrower);

    book.checkout("Ada");
    let current_borrower = book.borrower();
    println!("checked out: {:?}", current_borrower);

    book.return_book();
    let borrower_after_return = book.borrower();
    println!("available: {:?}", borrower_after_return);
}
