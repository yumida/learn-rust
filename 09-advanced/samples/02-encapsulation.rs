// 02 - Encapsulation: privat by default, batas modul, sealed trait
mod bank {
    pub struct Account {
        owner: String, // privat di modul bank
        balance: i64,
    }

    impl Account {
        pub fn new(owner: &str, balance: i64) -> Result<Self, String> {
            if balance < 0 {
                return Err("saldo awal tidak boleh negatif".to_string());
            }
            Ok(Account {
                owner: owner.to_string(),
                balance,
            })
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }

        pub fn deposit(&mut self, amount: i64) -> Result<(), String> {
            if amount <= 0 {
                return Err("jumlah harus positif".to_string());
            }
            self.balance += amount;
            Ok(())
        }

        pub fn withdraw(&mut self, amount: i64) -> Result<(), String> {
            if amount > self.balance {
                return Err("saldo tidak cukup".to_string());
            }
            self.balance -= amount;
            Ok(())
        }
    }

    mod sealed {
        pub trait Sealed {}
    }

    pub trait Audited: sealed::Sealed {
        fn audit(&self) -> String;
    }

    impl sealed::Sealed for Account {}

    impl Audited for Account {
        fn audit(&self) -> String {
            format!("{}|{}", self.owner, self.balance)
        }
    }

    // Tipe privat: tidak bisa dipakai di luar modul
    struct Secret(String);

    impl Secret {
        fn new(value: &str) -> Self {
            Secret(value.to_string())
        }

        fn reveal(&self) -> &str {
            &self.0
        }
    }

    pub fn secret_demo() -> String {
        let secret = Secret::new("rahasia");
        secret.reveal().to_string()
    }
}

use bank::{Account, Audited};

fn main() {
    let mut account = Account::new("Budi", 100).unwrap();
    println!("{}", account.audit());
    account.deposit(50).unwrap();
    account.withdraw(30).unwrap();
    println!("saldo = {}", account.balance());

    let secret = bank::secret_demo();
    println!("secret = {secret}");

    // account.balance = 0;  // error E0616: field privat
    // Account::new("X", -1); // Err, bukan panic
}
