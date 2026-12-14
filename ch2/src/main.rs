extern crate rand;
use std::io;
use std::process;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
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
        let user_guess_num = match user_guess.trim().parse::<i32>() {
            Ok(n) => n,
            Err(e) => {
                println!("Failed to parse: {}", e);
                process::exit(1);
            }
        };

        // compare
        match user_guess_num.cmp(&secret_number){
            Ordering::Equal => {
                println!("You nailed it!");
                is_found = true;
            },
            Ordering::Greater => println!("Too high"),
            Ordering::Less => println!("Too low")
        }
    }

}
