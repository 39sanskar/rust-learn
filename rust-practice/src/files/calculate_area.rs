enum Shape {
  Rectangle(f64, f64),   // width, height
  Circle(f64),           // radius
  Square(f64),           // side
}

impl Shape {
    // Method to calculate area
    fn area(&self) -> f64 {
        match self {
            Shape::Rectangle(w, h) => w * h,
            Shape::Circle(r) => 3.14 * r * r,
            Shape::Square(s) => s * s,
        }
    }

    // Method to describe the shape
    fn describe(&self) {
        match self {
            Shape::Rectangle(w, h) =>
                println!("Rectangle: width = {}, height = {}", w, h),
            Shape::Circle(r) =>
                println!("Circle: radius = {}", r),
            Shape::Square(s) =>
                println!("Square: side = {}", s),
        }
    }
}
pub fn show_calculate_area() {
  let rect = Shape::Rectangle(1.0, 2.4);
  let circle = Shape::Circle(1.0);
  let square = Shape::Square(4.0);

  print_shape_info(&rect);
  print_shape_info(&circle);
  print_shape_info(&square);

}

fn print_shape_info(shape: &Shape) {
  shape.describe();
  let area = shape.area();
  println!("Area: {}\n", area);
}
