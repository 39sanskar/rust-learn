pub fn str_example() {
    let sentence = String::from("my name is sanskar");

    let first = get_nth_word(&sentence, 1);
    let second = get_nth_word(&sentence, 2);
    let third = get_nth_word(&sentence, 3);
    let fourth = get_nth_word(&sentence, 4);

    println!("1st word: {}", first);
    println!("2nd word: {}", second);
    println!("3rd word: {}", third);
    println!("4th word: {}", fourth);
}

fn get_nth_word(sentence: &str, n: usize) -> String {
    sentence
        .split_whitespace()
        .nth(n - 1)
        .unwrap_or("")
        .to_string()
}
