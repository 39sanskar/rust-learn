/*

The Rules of References

- At any given time, you can have either one mutable reference or any number of immutable references.
- References must always be valid.

*/

pub fn show_reference(){
  let s1 = String::from("sanskar");
  let s2 = &s1;
  let s3 = &s1;
  println!("number is {}, {}, {}", s1, s2, s3);
  // But if i make one of these, even one mutable reference then i can not have an immutable references 
}

/*

fn main() {
  let mut s1 = String::from("Sanskar");
  let s2 = &mut s1;
  let s3 = &s1;
  println!("number is {}, {}, {}", s1, s2, s3);
  // But if i make one of these, even one mutable reference then i can not have an immutable references.

  // if there is one thing that is changing the value on the heap their should not be another thing to read the value. that can also lead to memeory issues. 
}


*/
