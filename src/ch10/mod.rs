// ch10 introduces generics and traits

// ------ GENERICS
// T is a placeholder geenric type, which can take on any value
// but there is nothing special about calling it "T"
struct Point<T> {
    // the T here in the signature just declares that we are using some generic type we are calling T
    x: T,
    y: T,
}

// This is just as valid:
// struct AnotherPoint<MyTp, U> {
//     x: MyTp,
//     y: U, // U and MyTp can still be the same type, such as i32, but thy do not have to be
// }

impl<T> Point<T> {
    // woah, why the double above?
    // the first declaration, after `impl` is defining it for use.
    // then in Point<T>, it's actually using it

    fn x(&self) -> &T {
        &self.x
    }
    fn y(&self) -> &T {
        &self.y
    }
}

// we can also implement methods for only specific types, such as:
impl Point<String> {
    fn print_values(&self) {
        println!("x: {:?}, y: {:?}", &self.x, &self.y);
    }
}

fn too_generic() {
    let my_point = Point { x: 5, y: 10 };
    println!("x: {}, y: {}", my_point.x(), my_point.y());

    let another_p = Point {
        x: String::from("Bonjour"),
        y: String::from("Monde"),
    };
    another_p.print_values();
    // my_point.print_values(); <-- this would panic!
}

// ------ TRAITS

// traits are like interfaces, forward contracts that guarantee that certain methods will be developed and available on a type
// for example, we may have a trait `Underwriteable`, which guarantees that there will be methods such as `LTV()` and `DSCR()`
// we can then write different Loan Type structs, and they can share the trait `Underwriteable`, meaning they all have an LTV and DSCR method
// even if those methods are implemented differently for each loan type.

// Rust doesn't have traditional OOP inheritance. Below is one way to kind of achieve struct inheritance

pub struct Loan<T> {
    pub amount: f64,
    pub interest_rate: f64,
    pub amortization_months: u32,
    pub property_value: f64,
    pub program: T, // holds specific loan program details
}

pub trait LoanProgram {
    fn effective_noi(&self) -> f64;

    // Optional: default implementation of debt service cal
    // which HUD or other can override if needed (e.g., MIP mortgage insurance)
    fn annual_debt_service(&self, loan_amount: f64, rate: f64, months: u32) -> f64 {
        let monthly_rate = rate / 12.0;
        let payment =
            loan_amount * (monthly_rate / (1.0 - (1.0 + monthly_rate).powi(-(months as i32))));

        payment * 12.0
    }
}

impl<P: LoanProgram> Loan<P> {
    // these methods are defined here so that we have access
    // to the Loan struct fields, such as `self.program`

    pub fn noi(&self) -> f64 {
        self.program.effective_noi()
    }

    pub fn debt_service(&self) -> f64 {
        self.program
            .annual_debt_service(self.amount, self.interest_rate, self.amortization_months)
    }

    pub fn dscr(&self) -> f64 {
        self.noi() / self.debt_service()
    }

    pub fn ltv(&self) -> f64 {
        self.amount / self.property_value
    }
}

pub struct FNMAProgram {
    pub name: String,
    pub uw_noi: f64, // will be accessible via Loan.special.uw_noi
}

impl LoanProgram for FNMAProgram {
    fn effective_noi(&self) -> f64 {
        self.uw_noi
    }
}

pub type FNMALoan = Loan<FNMAProgram>;

impl FNMALoan {
    pub fn new(
        amount: f64,
        interest_rate: f64,
        amortization_months: u32,
        property_value: f64,
        uw_noi: f64,
    ) -> Self {
        Self {
            amount,
            interest_rate,
            amortization_months,
            property_value,
            program: FNMAProgram {
                name: "Fannie Mae".to_string(),
                uw_noi,
            },
        }
    }
}

pub struct HUDProgram {
    pub name: String,
    pub historical_noi: f64, // slightly different than FNMALoan, for demo
    pub mip_rate: f64,
}

impl LoanProgram for HUDProgram {
    fn effective_noi(&self) -> f64 {
        self.historical_noi
    }
    // HUD overrides debt service to include MIP!
    fn annual_debt_service(&self, loan_amount: f64, rate: f64, months: u32) -> f64 {
        let base_ds = (loan_amount * (rate / 12.0))
            / (1.0 - (1.0 + rate / 12.0).powi(-(months as i32)))
            * 12.0;

        base_ds + (loan_amount * self.mip_rate)
    }
}

pub type HUDLoan = Loan<HUDProgram>;

impl HUDLoan {
    pub fn new(
        amount: f64,
        interest_rate: f64,
        amortization_months: u32,
        property_value: f64,
        historical_noi: f64,
        mip_rate: f64,
    ) -> Self {
        Self {
            amount,
            interest_rate,
            amortization_months,
            property_value,
            program: HUDProgram {
                name: "HUD".to_string(),
                historical_noi,
                mip_rate,
            },
        }
    }
}

// Add wrapper enum so that we can store fannie loans and hud loans into a single vec (and similar operations)
pub enum LoanType {
    FNMA(FNMALoan),
    HUD(HUDLoan),
}

impl LoanType {
    // this is necessary, since Enums don't auto inherit the methods of their children
    // an cleaner alternative is further use of traits, but it gets complicated - so keeping explicit here
    pub fn name(&self) -> &String {
        match self {
            LoanType::FNMA(loan) => &loan.program.name,
            LoanType::HUD(loan) => &loan.program.name,
        }
    }

    pub fn noi(&self) -> f64 {
        match self {
            LoanType::FNMA(loan) => loan.noi(),
            LoanType::HUD(loan) => loan.noi(),
        }
    }

    pub fn debt_service(&self) -> f64 {
        match self {
            LoanType::FNMA(loan) => loan.debt_service(),
            LoanType::HUD(loan) => loan.debt_service(),
        }
    }

    pub fn dscr(&self) -> f64 {
        match self {
            LoanType::FNMA(loan) => loan.dscr(),
            LoanType::HUD(loan) => loan.dscr(),
        }
    }

    pub fn ltv(&self) -> f64 {
        match self {
            LoanType::FNMA(loan) => loan.ltv(),
            LoanType::HUD(loan) => loan.ltv(),
        }
    }
}

// allows us to easily convert a FNMALoan to LoanType enum
impl From<FNMALoan> for LoanType {
    fn from(loan: FNMALoan) -> Self {
        LoanType::FNMA(loan)
    }
}

impl From<HUDLoan> for LoanType {
    fn from(loan: HUDLoan) -> Self {
        LoanType::HUD(loan)
    }
}

fn good_traits() {
    let property_value = 15_000_000.;

    let fnma_loan = FNMALoan::new(7_600_000., 0.0685, 30 * 12, property_value, 750_000.);
    let hud_loan = HUDLoan::new(9_400_000., 0.055, 35 * 12, property_value, 750_000., 0.0045);

    let loan_options: Vec<LoanType> = vec![fnma_loan.into(), hud_loan.into()];

    for option in loan_options {
        println!(
            "{} -- DSCR: {:.2}x | LTV: {:.1}% | NOI: ${:.2} | Pmt: ${:.2}",
            option.name(),
            option.dscr(),
            option.ltv() * 100.0,
            option.noi(),
            option.debt_service()
        );
    }
}

pub fn run() {
    too_generic();
    good_traits();
}
