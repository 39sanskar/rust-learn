enum Shape {
  Rectangle(f64, f64),
  Circle(f64),
}

pub fn show_calculation() {
  let rect = Shape::Rectangle(5.0, 8.7);
  let rect_area = calculate_area(rect);
  println!("Area of rectangle: {}", rect_area);

  let circle = Shape::Circle(9.8);
  let circle_area = calculate_area(circle);
  println!("Area of circle: {}", circle_area);
}

fn calculate_area(shape: Shape) -> f64{
  match shape {
    Shape::Rectangle(a, b) => a * b,
    Shape::Circle(r) => 3.14 * r * r,
  }
}
