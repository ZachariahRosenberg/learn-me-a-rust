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

fn main() {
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
}
