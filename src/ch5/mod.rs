// Ch5 covers Structs

#[derive(Debug)] // Rust opt in to debug info
struct Rectangle {
    width: f64,
    length: f64,
}

impl Rectangle {
    // associated fn, no self
    fn create_square(size: f64) -> Rectangle {
        Rectangle {
            width: size,
            length: size,
        }
    }

    // methods, with self
    fn area(&self) -> f64 {
        self.width * self.length
    }

    fn can_fit_inside(&self, other_rect: &Rectangle) -> bool {
        self.width < other_rect.width && self.length < other_rect.length
    }
}

// Rust does not have constructors, like __init__
// instead, Rust relies on private/public methods

struct User {
    pub username: String, // public property
    id: i32,              // private property - caller can NOT set this value directly
}

// There is no way to instantiate the above struct from a caller, since ID is not `Option`
// but there is no way to set the value outside the below `new` method

impl User {
    // by convention, have a method `new`
    pub fn new(username: String) -> Self {
        Self { username, id: 123 }
    }

    // getter method
    pub fn id(&self) -> i32 {
        self.id
    }
}

// if all properties are public, it is still possible to restrict direct instantiation using attribute #[non_exhaustive]
#[non_exhaustive]
struct PublicUser {
    pub username: String,
    pub id: i32,
}

impl PublicUser {
    pub fn new(username: String) -> Self {
        Self { username, id: 321 }
    }

    // id getter not necessary
}

pub fn run() {
    let s = Rectangle::create_square(5.);
    println!("Our square: {:#?}", s);
    println!("Square area: {}", s.area());

    let r = Rectangle {
        width: 2.5,
        length: 3.3,
    };

    println!("Our rect: {:#?}", r); // uses :? to call the debug formatting trait

    let shape_area = r.area();
    println!("Shape area: {}", shape_area);

    let bigger_r = Rectangle {
        width: r.width * 2.,
        length: r.length * 2.,
    };

    let smaller_r = Rectangle {
        width: r.width / 2.,
        length: r.length / 2.,
    };

    let skinnier_r = Rectangle {
        width: r.width / 2.,
        ..r // spread operator for object destructuring! cool!
    };

    println!(
        "our rect {} fit inside bigger rect.",
        if r.can_fit_inside(&bigger_r) {
            "can"
        } else {
            "can't"
        }
    );
    println!(
        "our rect {} fit inside smaller rect.",
        if r.can_fit_inside(&smaller_r) {
            "can"
        } else {
            "can't"
        }
    );
    println!(
        "our rect {} fit inside skinnier rect.",
        if r.can_fit_inside(&skinnier_r) {
            "can"
        } else {
            "can't"
        }
    );

    let u = User::new(String::from("user1"));
    println!("User 1: {} with id: {}", u.username, u.id());

    let u2 = PublicUser::new(String::from("user2"));
    println!("User 2: {} with id: {}", u2.username, u2.id);
}
