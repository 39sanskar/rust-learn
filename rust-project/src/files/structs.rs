// Structs in Rust let you group related data together,
// similar to objects in JavaScript.

#[allow(dead_code)]

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

pub fn show_structs() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    println!("User 1 username: {}", user1.username);
}

// #[allow(dead_code)]:
// prevents Rust from warning about unused code
// useful when learning, experimenting, or scaffolding
// has no effect on performance or binary size
// is only about compiler warnings


// Implementing structs
// You can also implement structs, which means you can attach functions to instances of structs.

struct Rect {
  width: u32,
  height: u32,
}

impl Rect {
  fn area(&self) -> u32 { // self variable can access all the property.
    return self.width * self.height
  }
  fn perimeter(&self) -> u32 {
    return 2 * (self.width + self.height);
  }
}

pub fn implement_structs() {
  let rect = Rect {
      width: 30,
      height: 50,
  };
  println!("The area of the rectangle is {}", rect.area());
  println!("The perimeter of the rectangle is {}", rect.perimeter())
}
