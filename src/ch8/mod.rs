// Ch 8 goes over vectors and hashes
use std::collections::HashMap;

fn fun_with_vectors() {
    // call macro to create vector in line (otherwise, use Vec<t> = Vec::new())
    // vector items must all be of same type
    let mut v1 = vec![1, 2, 3];
    v1.push(4);
    println!("{:?}", v1);

    // let ref_to_v = &v1[0]; // these creates an immutable ref
    v1.push(5); // which makes this operation illegal!
    // println!("{}", ref_to_v); // above op only breaks if we re-use ref_to_v

    let ref_to_v1 = v1.get(4);

    match ref_to_v1 {
        Some(i) => println!("{}", i),
        None => println!("Nada!"),
    }

    // use enums to store multiple types of values in a vec
    #[derive(Debug)]
    enum MyTypes {
        Int(i64),
        Float(f64),
        Text(String),
    }
    let mixed_vector = vec![
        MyTypes::Int(2),
        MyTypes::Text(String::from("oy!")),
        MyTypes::Float(1.1),
    ];

    for i in mixed_vector {
        match i {
            MyTypes::Int(ref n) => println!("Int: {:?}", n),
            MyTypes::Float(ref n) => println!("Float: {:?}", n),
            MyTypes::Text(ref t) => println!("Text: {:?}", t),
        }
    }
}

fn string_stuff() {
    let s = "let's".to_string();
    let s1 = String::from(" begin"); // String::from and .to_string are identical
    let s2 = s + &s1; // the + concat operator will actually take ownership of `s`, which means `s` is now dropped... s1 is a ref
    println!("{}", s2); // let's begin

    // because that + concat is weird with ownership on first param, we can also do this
    let s3 = "cleaner slate";
    let s4 = "k thx";
    let s5 = format!("{s2} with a {s3}. {s4}");
    println!("{}", s5); // let's begin with a cleaner slate. k thx -- s2,s3,s4 are still useable.
}

fn getting_hashy() {
    let mut scores = HashMap::new(); //no way to initialize with values

    scores.insert("Blue".to_string(), 2);
    scores.insert("Red".to_string(), 3);

    for (k, v) in &scores {
        println!("{} team: {}", k, v);
    }

    // well this isn't pretty
    // get() returns an option and reference. unwrap gets value or returns value given if none
    let blue_score = scores.get("Blue").unwrap_or(&0);
    println!("Blue team has score: {}", blue_score);

    // conditionally insert a new value using entry + or_insert
    scores.entry("Yellow".to_string()).or_insert(0);
    println!("{scores:?}");
    println!("{:?}", scores.entry("Green".to_string())); // Entry(VacantEntry("Green"))

    let text = "here is a sentence of text, or maybe a text of a sentence?";
    let mut word_count = HashMap::new();
    for w in text.split(" ") {
        let count = word_count.entry(w).or_insert(0);
        *count += 1;
    }
    println!("{word_count:?}");
}

fn q1() {
    // given a list of integers, use a vector and return the median and mode of the list

    fn median(v: &Vec<i64>) -> f64 {
        if v.len() < 1 {
            return 0.;
        }

        // copy vec so we can sort
        let mut v_copy = v.clone();
        v_copy.sort();

        let vector_len = v_copy.len();
        match vector_len % 2 {
            0 => return (v_copy[(vector_len / 2) - 1] + v_copy[vector_len / 2]) as f64 / 2.,
            _ => return v_copy[(vector_len - 1) / 2] as f64, // Integer division automatically rounds down, but for clarity...
        }
    }

    fn mode(v: &Vec<i64>) -> i64 {
        let mut number_count = HashMap::new();
        for i in v {
            let count = number_count.entry(i).or_insert(0);
            *count += 1;
        }

        let mut highest_count = 0;
        let mut highest_key = 0;

        for (k, v) in number_count {
            if v > highest_count {
                highest_count = v;
                highest_key = *k;
            }
        }

        return highest_key;
    }

    println!("Median: {}", median(&vec![5, 1, 4, 2, 10, 15, 6, 3])); // Median: 4.5
    println!(
        "Mode: {}",
        mode(&vec![1, 2, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 4])
    ); // Mode: 2
}

fn q2() {
    // convert strings to pig latin

    fn is_vowel(c: &char) -> bool {
        let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
        return vowels.contains(&c);
    }

    fn pigify(word: &String) -> String {
        let word_chars: Vec<char> = word.chars().collect();
        if let Some(s) = word_chars.get(0) {
            if is_vowel(&s) {
                return format!("{word}-hey");
            } else {
                let first_half: String = word_chars[1..].iter().collect();
                return format!("{first_half}-{s}ay");
            }
        }

        return word.clone();
    }

    let original_word = "porsche".to_string();
    println!(
        "Pig latin converter: {} -> {}",
        original_word,
        pigify(&original_word)
    );
}

#[allow(dead_code)]
fn q3() {
    // using a hash map and vectors, create a text interface to allow a user to add
    // employee names to a department in a company, i.e. "Add Sally to Engineering"
    // then let a user retrieve a list of all people, by department or overall, sorted alphabetically
}

pub fn run() {
    fun_with_vectors();
    println!("-=-------");
    string_stuff();
    println!("-=-------");
    getting_hashy();

    q1();
    println!("-=-------");
    q2();
}
