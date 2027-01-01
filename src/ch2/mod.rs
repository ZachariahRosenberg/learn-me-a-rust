extern crate rand;
use rand::Rng;
use std::cmp::Ordering;
use std::error::Error;
use std::io::{self, Read};
#[cfg(test)]
mod tests;

fn generate_secret_number() -> u32 {
    rand::thread_rng().gen_range(1, 101)
}

fn get_user_input() -> Result<u32, Box<dyn Error>> {
    // Ask user for input guess
    println!("Please enter a guess:");
    let mut user_guess = String::new();
    io::stdin()
        .read_to_string(&mut user_guess)
        .expect("Error reading line");

    parse_user_input(&user_guess)
}

fn parse_user_input(user_guess: &str) -> Result<u32, Box<dyn Error>> {
    // separate from get user input for testing
    Ok(user_guess.trim().parse()?)
}

fn compare_input_against_target(input: &u32, target: &u32) -> bool {
    // compare
    match input.cmp(target) {
        Ordering::Equal => {
            println!("You nailed it!");
            return true;
        }
        Ordering::Greater => println!("Too high"),
        Ordering::Less => println!("Too low"),
    }

    return false;
}

fn start_guessing_game() {
    println!("Let's begin...");
    // Generate random number
    let secret_number = generate_secret_number();

    let mut is_found = false;
    while !is_found {
        let user_guess: u32 = match get_user_input() {
            Ok(n) => n,
            Err(_) => continue,
        };

        is_found = compare_input_against_target(&user_guess, &secret_number);
    }
}

pub fn run() {
    println!("Ch2: The Guessing Game");
    println!("_________________");

    start_guessing_game();
}
