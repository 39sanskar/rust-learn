use rand::Rng;

pub fn generate_random_num() {
    let mut rng = rand::rng();
    let n = rng.random_range(u32::MIN..=u32::MAX);
    println!("Random Number: {}", n);
}


// cargo add rand => library for generation of the random numner.
