pub fn show_number() {
  let mut x: i32 = -5;   // mutable variable x 
  let mut y: u32 = 1000;
  let mut z: f32 = 1000.001;

  println!("x: {}, y: {}, z: {}", x, y, z);

  // intentional unused variable
  // _ means: ignore this value.
  for _i in 0..1000 {
      x = x + 100; 
      y = y + 1000;
      z = z + 10000.0;

  }
  println!("x = {}", x);
  println!("y = {}", y);
  println!("z = {}", z);

}

