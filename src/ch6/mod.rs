// Ch6 covers enums, match and nulls

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

impl Coin {
    fn value(&self) -> f32 {
        match self {
            Self::Penny => 0.01,
            Self::Nickel => 0.05,
            Self::Dime => 0.1,
            Self::Quarter => 0.25,
        }
    }
}

fn safe_add(x: Option<f64>, y: Option<f64>) -> f64 {
    let safe_x = match x {
        Some(i) => i,
        None => 0.,
        // other => 0., // not necessary since above 2 are exhaustive, but for illustrative purposes: other is a catch all
    };

    let safe_y = match y {
        Some(i) => i,
        _ => 0., // an alternative catch all option
    };

    safe_x + safe_y
}

fn fun_with_enums() {
    let c1 = Coin::Quarter;
    println!("Value of coin is {}", c1.value());

    let c2 = Coin::Penny;
    println!("Value of coin is {}", c2.value());

    let purse = vec![
        Coin::Penny,
        Coin::Quarter,
        Coin::Dime,
        Coin::Nickel,
        Coin::Quarter,
    ];

    fn add_it_up(purse: Vec<Coin>) -> f32 {
        let mut amount = 0.;
        for coin in purse {
            amount += coin.value()
        }
        amount
    }

    println!("Total: {:.2}", add_it_up(purse));

    // Practice with null values
    let x: Option<f64> = None; //Some(4.);
    let y = Some(5.); // Also results in a type of Option<f64>

    println!("x + y = {}", safe_add(x, y));

    // alt check option, using `if let`
    if let Some(safe_x) = x
        && let Some(safe_y) = y
    {
        println!("x + y = {}", safe_x + safe_y);
    }

    // Or the let else
    let Some(safe_x) = x else {
        // use case: an early exit
        println!("x is not safe!");
        return;
    };

    println!("value of safe_x + 1 = {}", safe_x + 1.); // safe_x has been declared and is usable
}

fn distinction_enums_structs() {
    // If Structs and Enums in rust allow for a collection of fields and methods, what is the difference?
    // Structs are largely an AND, whereas Enums are defined as an exclusive OR

    // Example

    #[derive(Debug)]
    #[allow(dead_code)]
    enum Status {
        Pending,
        InProgress,
        Approved,
        Rejected,
    }

    #[allow(dead_code)]
    struct Underwriting {
        status: Status,
        underwriter: Option<String>,
        approved_amount: Option<f64>,
        rejection_reason: Option<String>,
    }

    let loan = Underwriting {
        status: Status::Approved,
        underwriter: None,
        approved_amount: None,
        rejection_reason: Some(String::from("Insufficient DSCR")),
    };

    println!(
        "Our loan is {:?} with an amount {:?}",
        loan.status, loan.approved_amount
    ); //Our loan is Approved with an amount None!

    // The above is valid Rust code, but allows a loan to be status approved with no amount and a rejection reason! Struct is an AND
    // Instead, what if we defined underwriting as an enum?

    #[derive(Debug)]
    #[allow(dead_code)]
    enum UnderwritingEnum {
        Pending,
        InProgress {
            underwriter: String,
        },
        Approved {
            underwriter: String,
            approved_amount: f64,
        },
        Rejected {
            underwriter: String,
            rejection_reason: String,
        },
    }

    // We cannot construct an approved loan without an approved amount. Make illegal states unrepresentable!
    let new_loan = UnderwritingEnum::Approved {
        underwriter: String::from("McUnderwriterFace"),
        approved_amount: 30_000.0, // None creates an error!
    };

    match new_loan {
        UnderwritingEnum::Approved {
            approved_amount, ..
        } => println!(
            "Our new loan was approved with an amount {}",
            approved_amount
        ),
        UnderwritingEnum::Rejected {
            rejection_reason, ..
        } => println!("Our new loan was rejected because {}", rejection_reason),
        _ => println!("Our loan hasn't been approved yet"),
    }

    // We cannot provide a rejection reason for an approved loan. Neither is representable by our type.
}

pub fn run() {
    fun_with_enums();
    distinction_enums_structs();
}
