pub fn approach2() {
  let name = String::from("hello world");
  // ans = &name[0..index], ans is an immutable reference to name
  let mut space_index = 0;
  for i in name.chars() {
    if i == ' ' {
      break;
    }
    space_index = space_index + 1;
  }
  let ans = &name[0..space_index];
  println!("ans is {}", ans);
}


// 3 types of commonly used strings (there are actually mush more) important.

fn main() {
  let name = String::from("hello world"); // String type
  let string_slice = &name; // Has a 'view' into the original string/is a reference
  let string_literal = "hello"; // literal is also an str but it points directly to an address in the binary
}

