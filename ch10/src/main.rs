// ch10 introduces generics and traits

// T is a placeholder geenric type, which can take on any value
// but there is nothing special about calling it "T"
struct Point<T> {
    // the T here in the signature just declares that we are using some generic type we are calling T
    x: T,
    y: T,
}

// This is just as valid:
struct AnotherPoint<MyTp, U> {
    x: MyTp,
    y: U, // U and MyTp can still be the same type, such as i32, but thy do not have to be
}

impl<T> Point<T> {
    // woah, why the double above?
    // the first declaration, after `impl` is defining it for use.
    // then in Point<T>, it's actually using it

    fn x(&self) -> &T {
        &self.x
    }
    fn y(&self) -> &T {
        &self.y
    }
}

// we can also implement methods for only specific types, such as:
impl Point<String> {
    fn print_values(&self) {
        println!("x: {:?}, y: {:?}", &self.x, &self.y);
    }
}

fn main() {
    let my_point = Point { x: 5, y: 10 };
    println!("x: {}, y: {}", my_point.x(), my_point.y());

    let another_p = Point {
        x: String::from("Bonjour"),
        y: String::from("Monde"),
    };
    another_p.print_values();
    // my_point.print_values(); <-- this would panic!
}
