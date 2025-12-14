// References mean giving the address of a string rather then the ownership of the string over to a function.

pub fn show_reference() {
  let s1 = String::from("Hello Industry");
  let s2 = &s1;

  println!("{}", s2);
  println!("{}", s1); // This is valid, The first pointer wasn't invaidated
}

pub fn mutable_reference() {
  let mut s1 = String::from("Hello");
  update_word(&mut s1);
  println!("{}", s1);

  let mut s = String::from("Aman");
  update_str(&mut s);
  println!("{}", s);
}

fn update_word(word: &mut String) {
  word.push_str(" World")
}

fn update_str(s: &mut String) {
  s.push_str(" Mishra");
}
