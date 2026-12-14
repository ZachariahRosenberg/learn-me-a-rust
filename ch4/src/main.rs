// ch4 covers value ownership

fn main() {
    let s1 = String::from("Bonjour");
    takes_ownership(s1);
    //println!("{}", s1); WON'T COMPILE! s1 has been dropped

    println!("-----");
    
    let s1 = String::from("Buongiorno");
    let s1 = takes_and_gives_back_ownership(s1); // s1 redeclared, since it is dropped
    println!("{}", s1); // prints out s1

    println!("-----");

    let s2 = String::from("Ni hao");
    let s3 = borrows_value(&s2);
    println!("Original: {}, new value: {}", s2, s3); // s2 not dropped, and s3 returned

    println!("-----");

    let mut s4 = String::from("Dobar Dan");
    borrows_and_mutates_value(&mut s4);
    println!("{}", s4); // prints out mutated value of s4
}

fn takes_ownership(s: String){
    println!("I'll take that: {}", s);
    // no return, s is consumed and dropped
}

fn takes_and_gives_back_ownership(s: String) -> String {
    println!("Taking and returning: {}", s);
    return s; // adding return here explicitly just for reading purposes
}

fn borrows_value(s: &String) -> String {
    let mut s2 = String::from(s); // have to make a copy, since this fn is only borrowing s
    s2.push_str(" -- new");
    return s2;
}

fn borrows_and_mutates_value(s: &mut String) {
    s.push_str(" -- mutated!");
}

