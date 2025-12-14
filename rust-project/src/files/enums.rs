// Enums => Enums in rust are similar in Typescript.They allow you to define a type by enumerating its posible variants.

#[allow(dead_code)]
enum Direction {
    North,
    South,
    East,
    West,
}

pub fn show_enums() {
    let my_direction = Direction::South;
    move_around(my_direction);
}

fn move_around(direction: Direction) {
    match direction {
        Direction::North => println!("You moved north!"),
        Direction::South => println!("You moved south!"),
        Direction::East => println!("You moved east!"),
        Direction::West => println!("You moved west!"),
    }
}

// Another Example Enums with values

enum Shape {
    Circle(f64),         // radius
    Square(f64),         // side length
    Rectangle(f64, f64), // width, height
}

// Function to calculate area based on the shape
fn calculate_area(shape: Shape) -> f64 {
  match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(side) => side * side,
        Shape::Rectangle(width, height) => width * height,
  }
  
}

pub fn show_enums_with_value() {
    // Create instances of different shapes
    let circle = Shape::Circle(5.0);
    let square = Shape::Square(4.0);
    let rectangle = Shape::Rectangle(3.0, 6.0);

    println!("Area of circle: {}", calculate_area(circle));
    println!("Area of square: {}", calculate_area(square));
    println!("Area of rectangle: {}", calculate_area(rectangle));
}
