// Ch 9 is about error handling
use std::env;
use std::fs::File;
use std::io::{self, Read};

#[allow(dead_code)]
fn read_username_from_file(path: &str) -> Result<String, io::Error> {
    let mut username_file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}

// same as above function, using the "?" operator
// "?" is the same as the match Ok(), Err()
// "?" will coerce the Err return type to the fn error return type

fn read_username_from_file_short(path: &str) -> Result<String, io::Error> {
    let mut username = String::new();

    // chained "?" where both methods can early exit on err
    File::open(path)?.read_to_string(&mut username)?;

    // this can also be accomplished in one line, with simple fs::read_to_string(path)

    Ok(username)
}

// the "?" operator also works for Option types
fn last_char_of_first_line(text: &str) -> Option<char> {
    // the "?" will return early if next() returns a null
    // else it will unwrap the Some()
    text.lines().next()?.chars().last()
}

pub fn run() {
    let curr_path = env::current_dir().unwrap();
    println!("The current directory is {}", curr_path.display());

    let path = "assets/username.txt";
    match read_username_from_file_short(&path) {
        Ok(f) => println!("Success: {}", f),
        Err(e) => println!("Err: {}", e),
    }

    let example_string = String::from("this is my sentence.\nthere are, well, sentences");
    println!(
        "last char of first line: {}",
        last_char_of_first_line(&example_string).unwrap()
    );
}
