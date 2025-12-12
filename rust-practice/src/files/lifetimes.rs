// Q- Write a function that takes two strings as an input And returns the biggest amongest them

fn longest(a: String, b: String) -> String {
  if a.len() > b.len() {
    return a;
  } else {
    return b;
  }
}

pub fn show_longest() {
  let longest_str;
  let str1 = String::from("small");
  let str2 = String::from("longer");
  longest_str = longest(str1, str2);
  println!("{}", longest_str);
}
