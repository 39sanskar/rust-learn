pub fn show_move() {
  let mut s1 = String::from("Sanskar"); // s1 owns the String
  // String is heap-allocated → ownership rules apply

  s1 = do_something(s1); // s1 is moved into do_something
  // After this line:
  // s1 is temporarily invalid
  // s2 inside do_something now owns the string
  // You cannot use s1 until ownership comes back
  println!("number is {}", s1);
}

fn do_something(s2: String) -> String {
  println!("{}", s2);
  return s2; // here if you return s2 the ownership get move back to s1 
}

/*

Memory Visualization:

show_move:
s1 ──► "Sanskar"

move to function
do_something:
s2 ──► "Sanskar"

return ownership
show_move:
s1 ──► "Sanskar"


*/