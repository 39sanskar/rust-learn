// Slices let you reference a contiguous sequence of elements in a collection rather then the whole collection. A slice is a kind of reference, so it does not have ownership.

// Let understand why we need slices With a common example (from the rust book) of how it provides memeory safety.

// Q: write a function that takes a string as an input And returns the first word from it.


// Approach#1 - Return a new string

pub fn approach1() {
  let name = String::from("hello world");
  let ans = first_word(name);
  println!("ans is {}", ans);
}

fn first_word(str: String) -> String {
  let mut ans = String::from(""); // create a new empty String to store the result.
  for i in str.chars() {
    /* 
      str.chars() returns an iterator over characters of the String.
      Example for "hello world":
      'h', 'e', 'l', 'l', 'o', ' ', 'w', ...
    */  
    if i == ' ' { 
      // When loop finds ' ' (space), it stops.
      // So the loop only collects characters of the first word.
      break;
    }
    ans.push_str(&i.to_string());
    // Convert the character i into a string
    // Then append it to ans
  }
  return ans;
}

// Approach#1 problems - 
// 1. We take up double the memory
// 2. If the 'name' string gets 'cleared', 'ans' still has 'hello' as the value in it.

// What we want is a 'view' into the original string And not copy it over.
