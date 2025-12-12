// Write a function that reads the contents of a file.

use std::fs::read_to_string; // imported  read_to_string function which comes from standard library. 

pub fn content_read() {
  let result = read_from_file_aman( String::from("a.txt"));
  match result {
    Ok(data) => println!("File Contents: {}", data),
    Err(err) => println!("Error: {}", err),
  }
}

fn read_from_file_aman(file_path: String) -> Result<String, String> {
  let result = read_to_string(file_path);
  match result {
    Ok(data) => Ok(data),
    Err(_err) => Err(String::from("Contents not found")),
  }
}
