//making the account entity
struct Account {
    balance: usize,

    //invariant -> no negative balance, account id is immutable, account will be only inside ledger
    //Accounts need to send their id along with the transactions and other can see which accounts has what kind of
    //balance based on their public key-> if the private key is shown then you are done
}
//now let us make something like the ledger
struct Transaction {
    from_account: usize,
    to_account: usize,
    amount: usize,
    // transactions must be inside the ledger
}

struct Ledger {
    transactions: Vec<Transaction>,
    accounts: Vec<Account>,
    //invariant -> no negative balance
    //invariant -> account id is immutable
    //invariant -> account will be only inside ledger
    // Only ledger is allowed to change acocunt and their balances
    //Leger will give some initial fund to all coming accounts
}

impl Ledger {
    fn new() -> Self {
        Ledger {
            transactions: Vec::new(),
            accounts: Vec::new(),
        }
    }

    fn add_transaction(&mut self, source_acc: usize, dest_acc: usize, amount: usize) -> String {
        self.accounts[source_acc].balance -= amount;
        self.accounts[dest_acc].balance += amount;
        self.transactions.push(Transaction {
            from_account: source_acc,
            to_account: dest_acc,
            amount,
        });
        return "Transaction added successfully".to_string();
    }

    fn is_account_valid(&mut self, idx: usize) -> bool {
        if idx > self.accounts.len() - 1 {
            return false;
        }
        return true;
    }

    fn transferCoins(&mut self, source_acc: usize, dest_acc: usize, amount: usize) -> String {
        //find the source account
        if !self.is_account_valid(source_acc) {
            return String::from("Source account does not exist");
        }

        if self.accounts[source_acc].balance < amount {
            return "Your account has not that much balance".to_string();
        }
        let mut dest_idx;

        if !self.is_account_valid(dest_acc) {
            dest_idx = self.newAccount();
        } else {
            dest_idx = dest_acc;
        }

        self.add_transaction(source_acc, dest_idx, amount);
        return String::from("Transfer Success");
    }

    fn newAccount(&mut self) -> usize {
        self.accounts.push(Account {
            balance: 0,
        });

        return self.accounts.len() - 1;
    }
}

fn main() {}
