// Generic Type parameters, Trait Bounds, and Lifetimes Together

use std::fmt::Display;

fn longest_with_an_announcement<'a, T>(
  x: &'a str,
  y: &'a str,
  ann: T,
) -> &'a str
where 
   T: Display,
{
  println!("Announcement! {ann}");
  if x.len() > y.len() {
    x
  } else {
    y
  }
}

pub fn show_announcement() {
    let s1 = "hello";
    let s2 = "world!";
    let msg = 100; // implements Display

    let result = longest_with_an_announcement(s1, s2, msg);
    println!("Longest: {}", result);
}
