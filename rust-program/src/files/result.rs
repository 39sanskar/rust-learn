use std::fs::read_to_string;

pub fn show_result() {
  let ans = read_from_file_aman(String::from("file.txt"));

  match ans {
    Ok(content) => println!("File content:\n{}", content),
    Err(err) => println!("Error: {}", err),
  }
}

fn read_from_file_aman(file_path: String) -> Result<String, String> {
  match read_to_string(&file_path) {
    Ok(data) => Ok(data),
    Err(_) => Err(format!("Failed to read file: {}", file_path)),
  }
}
