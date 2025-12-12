// Borrowing means: Instead of giving ownership of a value, you give temporary access to it.
// You lend a value to another function without transferring ownership.

pub fn show_borrow() {
  let s1 = String::from("Sanskar"); 
  // Allocates memory in the heap for "Sanskar"
  // Stores its pointer, length, and capacity in the stack

  do_something(&s1); 
  // &s1 is a reference to the string, NOT ownership.
  // This means s1 is NOT moved
  // The function receives a borrow (an immutable reference)

  println!("number is {}", s1); // prints: number is Sanskar.
  // s1 still owns the String
  // Using &s1 did NOT take ownership
}

fn do_something(s2: &String) {
  // s2 points to the same heap data as s1
  // But it cannot modify it (because &String is immutable)
  println!("{}", s2); // prints tthe string "Sanskar"
}


/* 

- Immutable Borrow (&T)
Rules:
Any number of immutable references allowed at the same time.
No one can modify the data while immutable borrows exist.

let s = String::from("Hello");
let r1 = &s;
let r2 = &s;
println!("{}, {}", r1, r2); // allowed


- Mutable Borrow (&mut T)
Rules:
Only one mutable reference allowed at a time.
OR many immutable references OR one mutable — not both.

let mut s = String::from("Hello");
let r1 = &mut s;
println!("{}", r1);
// let r2 = &mut s;  // ERROR: cannot have two mutable borrows

*/
