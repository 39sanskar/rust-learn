pub fn ownership_example() {
  let my_string = String::from("hello");
  takes_ownership(my_string.clone()); // clone() creates a deep copy of the String on the heap. {it take more space in operating system.}
  // copying is so expansive 
  println!("{}", my_string);
  // my_string is still valid here!
}

fn takes_ownership(some_string: String) {
  println!("{}", some_string);
  // some_string goes out of scope here and is dropped.
}

// if you clone the string its like this women Rehena sending her sister to takes ownership you go, you have a new boyfriend some_string i am going to remain loyal to my boyfriend  my_string 

