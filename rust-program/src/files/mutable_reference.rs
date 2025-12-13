pub fn show_mutable() {
  let mut s1 = String::from("Aman");
  do_something(&mut s1);
  println!("String is {}", s1);
}

fn do_something(s2: &mut String) {
  s2.push_str(" mishra");
  println!("{}", s2);
}

