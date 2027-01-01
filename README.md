![Rust Logo](assets/rust-logo.svg)
# The Rust Programming Language

This repo is a personal follow along of the exercises and projects found in the book [The Rust Programming Language](https://nostarch.com/rust-programming-language-3e).

Each chapter is organized as its own `rust crate`. To use, change into a specific chapter directory and run `cargo run`. 

*Note: this repo is just for learning. Much of the code, such as tests, structs are not implemented optimally, but either follow along the book or are just for learning purposes. In short - this is not how one should actually write rust.*

## Example

To run the guessing game from Chapter 2:

```
# Clone repo if haven't done so
git clone https://github.com/ZachariahRosenberg/learn-me-a-rust

# Enter ch2 directory
cd learn-me-a-rust/ch2

# Run program
cargo run
```

Output:

```
Compiling ch2 v0.1.0 (/Users/YOU/learn-me-a-rust/starch-textbook-exercises/ch2)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.63s
     Running `target/debug/ch2`
Guessing game!
_________________
Please enter a guess:
```

## Rust documentation

To use the built-in cargo docs, enter a chapter directory and run `cargo doc --open`:

```
cd ch2 && cargo doc --open
```

This will include docs for external dependencies, such as `rand`