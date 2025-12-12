// What if you want to borrow to mutate the value.

fn create_string() {
  let mut s1: String = String::from("Aman Meri");
  // s1 is created and is mutable, so it can be changed.
  // Memory: Stack holds pointer, length, capacity
  // Heap holds the characters: "Aman Meri"

  print_str( &mut s1);
  // You pass a mutable reference to the function.
  /*
  This means:
  - Ownership does NOT move to the function
  - But the function is allowed to modify the string
  - While mutable borrow exists, no one else can use or borrow s1
  */
  println!("{}", s1);
}

fn print_str(s2: &mut String) {
  s2.push_str( " Duniya");
}
// s2 points to the same string as s1
// But s2 has mutable access
pub fn show_borrow(){
  create_string();
}


