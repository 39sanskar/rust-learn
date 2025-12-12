// Enums let you enumerate over various types of a value

use std::io;

// 1. Basic Enum with variants
enum Shape {
    Circle(f64),          // radius
    Square(f64),          // side
    Rectangle(f64, f64),  // width, height
}

// 2. Implement functions for the enum
impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Square(s) => s * s,
            Shape::Rectangle(w, h) => w * h,
        }
    }

    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle(r) => 2.0 * std::f64::consts::PI * r,
            Shape::Square(s) => 4.0 * s,
            Shape::Rectangle(w, h) => 2.0 * (w + h),
        }
    }
}

// 3. Enum to show Result usage
enum InputError {
    InvalidNumber,
    NegativeValue,
}

// Converts user input into a Shape
fn create_circle_from_input() -> Result<Shape, InputError> {
    println!("Enter radius:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();

    let radius: f64 = match input.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(InputError::InvalidNumber),
    };

    if radius < 0.0 {
        return Err(InputError::NegativeValue);
    }

    Ok(Shape::Circle(radius))
}

// 4. Display logic for InputError
fn print_error(err: InputError) {
    match err {
        InputError::InvalidNumber => println!(" Please enter a valid number!"),
        InputError::NegativeValue => println!(" Value cannot be negative!"),
    }
}

// 5. Main public function
pub fn show_enum_example() {
    println!("--- ENUM EXAMPLE PROGRAM ---");

    // Example of creating enums directly
    let s1 = Shape::Square(5.0);
    println!("Square area: {}", s1.area());

    let s2 = Shape::Rectangle(4.0, 6.0);
    println!("Rectangle perimeter: {}", s2.perimeter());

    // Example using user input + Result + match
    match create_circle_from_input() {
        Ok(circle) => {
            println!("Circle area: {}", circle.area());
            println!("Circle perimeter: {}", circle.perimeter());
        }
        Err(err) => print_error(err),
    }

    // 6. Using `if let`
    let maybe_shape = Some(Shape::Square(10.0));

    if let Some(shape) = maybe_shape {
        println!("Shape exists! Area: {}", shape.area());
    }

    // 7. Using `while let`
    let mut list = vec![Shape::Square(2.0), Shape::Circle(3.0)];

    println!("--- Looping through shapes ---");
    while let Some(item) = list.pop() {
        println!("Area: {}", item.area());
    }
}  

