pub fn show_lifetime() {
  let ans;

  let str1 = String::from("small");
  {
    let str2 = String::from("longer");

    ans = longest(&str1, &str2);
  }

  println!("{}", s2);
}

fn longest<'a>(str1: &'a str, str2: &'a str) -> &'a str {
  if str1.len() > str2.len() {
    return str1;
  } else {
    return str2;
  }
} 

/*

In your main:
&str1 → lives until end of main
&str2 → lives only inside {} block

*/