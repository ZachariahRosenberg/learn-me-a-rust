extern crate rand;
use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn start_guessing_game() {
    println!("Guessing game!");
    println!("_________________");

    // Generate random number
    let secret_number = rand::thread_rng().gen_range(1, 101);

    let mut is_found = false;
    while !is_found {
        // Ask user for input guess
        println!("Please enter a guess:");
        let mut user_guess = String::new();
        io::stdin()
            .read_line(&mut user_guess)
            .expect("Error reading line");

        // Parse user input as integer
        let user_guess: u32 = match user_guess.trim().parse() {
            Ok(n) => n,
            Err(e) => {
                println!("Failed to parse: {}", e);
                continue;
            }
        };

        // compare
        match user_guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You nailed it!");
                is_found = true;
            }
            Ordering::Greater => println!("Too high"),
            Ordering::Less => println!("Too low"),
        }
    }
}

pub fn run() {
    start_guessing_game();
}
