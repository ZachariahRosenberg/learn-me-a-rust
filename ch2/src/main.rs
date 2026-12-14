extern crate rand;
use std::io;
use std::process;
use rand::Rng;

fn main() {
    println!("Guessing game!");
    println!("_________________");

    // Generate random number
    let random_number = rand::thread_rng().gen_range(1, 101); 

    let mut is_found = false;

    while !is_found {

        // Ask user for input guess
        println!("Please enter a guess:");
        let mut user_guess = String::new();
        io::stdin()
            .read_line(&mut user_guess)
            .expect("Error reading line");

        // Parse user input as integer
        let user_guess_num = match user_guess.trim().parse::<i32>() {
            Ok(n) => n,
            Err(e) => {
                println!("Failed to parse: {}", e);
                process::exit(1);
            }
        };

        // compare
        if user_guess_num == random_number {
            println!("You nailed it!");
            is_found = true;
        } else if user_guess_num < random_number {
            println!("Too low");
        } else {
            println!("Too high");
        }
    }

}
