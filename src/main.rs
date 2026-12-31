use std::io;

mod ch10;
mod ch2;
mod ch3;
mod ch4;
mod ch5;
mod ch6;
mod ch8;
mod ch9;

fn main() {
    println!("Which chapter would you like to run?");

    let mut user_selection_text = String::new();
    io::stdin()
        .read_line(&mut user_selection_text)
        .expect("Error reading line");
    let chapter_selection: u32 = user_selection_text
        .trim()
        .parse()
        .expect("Couldn't parse user selection");

    match chapter_selection {
        2 => ch2::run(),
        3 => ch3::run(),
        4 => ch4::run(),
        5 => ch5::run(),
        6 => ch6::run(),
        8 => ch8::run(),
        9 => ch9::run(),
        10 => ch10::run(),
        _ => println!("chapter not available!"),
    };
}
