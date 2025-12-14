pub fn str_example() {
  let sentence = String::from("my name is sanskar");
  let first_world = get_first_word(sentence);
  print!("First word is: {}\n", first_world);

}

fn get_first_word(sentence: String) -> String {
  let mut ans = String::from("");
  for char in sentence.chars() {
    ans.push_str(char.to_string().as_str());
    if char == ' ' {
      break;
    }
  }
  return ans;
}

// String is store in a place called heap
