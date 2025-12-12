/* 

fn longest(a: &str, b: &str) -> &str {
  if a.len() > b.len() {
    return a;
  } else {
    return b;
  }
}

pub fn show_longest() {
  let longest_str;
  let str1 = String::from("small");
  {
    let str2 = String::from("longer");

    longest_str = longest(&str1, &str2);
  } // here str2 goes out of scope.
  // Ownership rule => if a variable that owns some value out of scope the value is cleared from the heap.
  println!("{}", longest_str);
}

// problems => dangling pointer error.


*/

