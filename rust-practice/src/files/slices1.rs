// What we want is a 'view' into the original string And not copy it over.

pub fn approach1() {
  let   name = String::from("hello world");
  // ans = &name[0..index], ans is an immutable reference to name
  let ans = first_world(&name);
  println!("ans is {}", ans);
}

fn first_world(str: &String) -> &str {
  let mut space_index = 0;
  for i in str.chars() {
    if i == ' ' {
      break;
    }
    space_index = space_index + 1;
  }
  return &str[0..space_index];
}
