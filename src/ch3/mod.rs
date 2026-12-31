// Ch3

// Q1: create fahrenheit <--> celsius converter

fn f_to_c(f_temp: f64) -> f64 {
    (f_temp - 32.) * (5. / 9.)
}

fn c_to_f(c_temp: f64) -> f64 {
    c_temp * (9. / 5.) + 32.
}

fn convert_temp(temp: f64, starting_unit: &str) -> Result<f64, String> {
    let starting_unit = starting_unit.to_lowercase();

    if starting_unit == "f" || starting_unit == "fahrenheit" {
        Ok(f_to_c(temp))
    } else if starting_unit == "c" || starting_unit == "celsius" {
        Ok(c_to_f(temp))
    } else {
        Err(format!("Invalid starting_unit! Must be either 'f' or 'c'"))
    }
}

// Q2: Fibonacci
fn nth_fibonacci(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut values = vec![0u64, 1];

    for i in 1..n {
        let idx = i as usize;
        let new_value = values[idx] + values[idx - 1];
        values.push(new_value);
    }

    values.pop().expect("Out of range")
}

pub fn run() {
    let q1 = convert_temp(210.2, "f").unwrap();
    println!("Q1: {}", q1);

    let q2 = nth_fibonacci(50);
    println!("Q2: {}", q2);
}
