use std::io;
enum CustomOption {
  Some(i32),
  None,
}
pub fn show_first_a() {
  println!("Enter a string:");

  let mut input = String::new();
  io::stdin().read_line(&mut input).unwrap();

  // Trim whitespace
  let input = input.trim().to_string();

  // Validate input
  if input.is_empty() {
    println!("Please provide a valid input string");
    return;
  }
  let index = find_first_a(input);

  match index {
    CustomOption::Some(value) => println!("index is {}", value),
    CustomOption::None => println!("a is not found"),
  }
}

fn find_first_a(s: String) -> CustomOption { 
  
   for (index, char) in s.chars().enumerate() {
       if char == 'a' || char == 'A' {
        return CustomOption::Some(index as i32);
       }
   }  
   return CustomOption::None;
}


// Code Using Option<i32>

// pub fn show_first_a() {
//     println!("Enter a string:");

//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();

//     let input = input.trim().to_string();

//     if input.is_empty() {
//         println!("Please provide a valid input string");
//         return;
//     }

//     let index = find_first_a(input);

//     match index {
//         Some(value) => println!("index is {}", value),
//         None => println!("a is not found"),
//     }
// }

// fn find_first_a(s: String) -> Option<i32> { // signed number
//   // whenever you want to return null , nil from a function the better way to do is not return -1 or an empty string. return Option of the acctual return value.
//     for (index, ch) in s.chars().enumerate() {
//         if ch == 'a' {
//             return Some(index as i32);
//         }
//     }
//     None
// }

