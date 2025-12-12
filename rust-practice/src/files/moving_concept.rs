/* 

fn main() {
  let s1: String = String::from("Hello"); // this string's owner is now become s2.
  let s2: String = s1; // whenever s2 goes out of scope you would try to remove data from the heap. and s1 would still pointing to that data here you would have a dangling pointer.

  // Print the string
  println!("{}", s1); // here Error is you are trying to borrow of moved value 's1'.
}

*/


// Ownership => only one owner at a time (if you have some value on the heap it can only have one owner.)

 
pub fn show_moving() {
  let a1 = String::from("Sanskar");
  let a2 = a1.clone(); // .clone() is a method that creates a deep copy of a value.

  println!("String is {}", a1);
  println!("String is {}", a2);
}

/* 

// Another way to write code 
fn main() {
  let s1 = String::from("Sanskar");

  // one optimal way is clone the string.
  do_something(s1.clone()); // in this line of code you said i take s2 as an input you passed s1  string over their. 
  println!("number is {}", s1);
}

fn do_something(s2: String) {
  println!("{}", s2);
}

*/
