enum Shape {
  Circle(f64),
  Square(f64),
  Rectangle(f64, f64),
}

// Function to calculate area based on the shape
fn calculate_area(shape: Shape) -> f64 {  // Return the result implicitly
  // calculate the area of the shape
  match shape {
    Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
    Shape::Square(side_length) => side_length * side_length,
    Shape::Rectangle(width, height) => width * height,
  }
}

pub fn show_program() {
  let circle = Shape::Circle(5.0);
  let square = Shape::Square(4.0);
  let rectangle = Shape::Rectangle(3.0, 6.0);

  println!("Circle area: {}", calculate_area(circle));
  println!("Square area: {}", calculate_area(square));
  println!("Rectangle area: {}", calculate_area(rectangle));
}
