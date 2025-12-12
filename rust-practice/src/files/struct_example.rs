struct Rect {
  width: i32,
  height: i32,
}

// this is a js class 
/*
  class Rect {
      constructor(width, height) {
          this.width = width;
          this.height = height;
      }

      area() {
          return this.width * this.height
      }

      static debug() {    // static function , this static function i can call directly on the class.

      }
  }
  const rect1 = new Rect(10, 20)
  console.log(rect1.area())
  console.log(Rect.debug()) 

*/
impl Rect {
  fn area(&self) -> i32 {
    self.width * self.height
  }
  fn perimeter(&self) -> i32 {
    2 * (self.width + self.height)
  }

  fn debug() -> i32 {
    return 1;
  }
}

pub fn struct_example() {
  let react1 = Rect {
    width: 10,
    height: 20,
  };
  println!("Area is {}", react1.area());
  println!("Perimeter is {}", react1.perimeter());
  println!("debug is {}", Rect::debug());
}
