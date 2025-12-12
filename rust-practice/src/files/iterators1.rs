// pub fn show_next_iterator() {
//     let mut v1 = vec![1, 2, 3];

//     let mut v1_iter = v1.iter_mut();

//     let first_number = v1_iter.next();   // Some(&mut 1)
//     let second_number = v1_iter.next();  // Some(&mut 2)
//     let third_number = v1_iter.next();   // Some(&mut 3)
//     let fourth_number = v1_iter.next();  // None (no more items)

//     println!("{:?}", first_number);
//     println!("{:?}", second_number);
//     println!("{:?}", third_number);
//     println!("{:?}", fourth_number);

//     println!("Final vector: {:?}", v1);
// }


// Acctually the iterator work

pub fn show_next_iterator() {
  let mut v1 = vec![1, 2, 3];

  let mut v1_iter = v1.iter_mut();

  while let Some(val) = v1_iter.next() {
    println!("{}", val);
  }

  println!("{:?}", v1); // here still have access to original vector.
}

