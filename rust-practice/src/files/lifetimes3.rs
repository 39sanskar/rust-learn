/* 

// Introduce generic lifetime annotation.

fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
  if first.len() > second.len() {
    return first;
  } else {
    return second;
  }
}

pub fn show_longest() {
  let longest_str;
  let str1 = String::from("small");
  {
    let str2 = String::from("longer");
    longest_str = longest(&str1, &str2) // error: borrowed value does not live long enough 
  }
  println!("This longest string is {}", longest_str); // borrowed later used here.
}

*/

