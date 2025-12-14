pub fn show_boolean() {
  let is_male = true;
  let is_above_18 = true;
  
  if is_male {
    println!("You are a male");

  } else {
    println!("You are not a male");
  }

  if is_male && is_above_18 {
    println!("You are a legal male");
  }
}
