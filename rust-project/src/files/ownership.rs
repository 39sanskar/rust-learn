// Passing strings (heap variables) to functions as args.

pub fn ownership_example() {
  let s1 = String::from("hello"); // s1 is no longer valid, moved on s2
  println!("{}", s1);
  let s2 = s1; 
 //  println!("{}", s1);
  println!("{}", s2);

}

// Rust says for these heap variable the owner goes out of scope  it will free the memory.

// Ownership => Anything on the heap will have an owner it can only have single owner at a time and whenever this owner goes out of scope this data gets clear.


// Another example of the same thing -
// if Rehena goes her self then she is like sorry some_string is now my owner sorry my_string you are no longer valid.
pub fn ownership_anotherway() {
  let my_string = String::from("Hi Hello");
  takes_ownership(my_string); // she cheats going into the function called takes_ownership()
//  println!("{}", my_string); // this line would cause a compiler error because ownership has been moved.
}

fn takes_ownership(some_string: String) {
  println!("{}", some_string); // some_string now owns the data.
}



