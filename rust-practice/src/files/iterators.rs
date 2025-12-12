// Iterating after creating an iterator.
pub fn show_iterator() {
  let v1 = vec![1, 2, 3]; // v1 is a vector containing three integers.

  let v1_iter = v1.iter();
  // .iter() creates an iterator that goes over references to vector elements.
  // v1_iter is does not become the owner of [1, 2, 3] these value. basically v1_iter points to these values [1, 2, 3] it borrows these values.

  for val in v1_iter {
    println!("Got: {val}");
  }

  println!("{:?}", v1); // After iteration is done the original vector is still valid.
}

//- The iter() method in rust provides a way to iterate over the elements of a collection by borrowing them.

//- you can't mutate the variable since we have an immutable reference to the internal elements.



pub fn show_mut_iterator() {
  let mut nums = vec![1, 2, 3]; // It must be mutable, because we want to change its elements.

  let iter = nums.iter_mut(); // .iter_mut() gives an iterator over mutable references to each element.

  for value in iter {
    *value = *value + 1;  // value inc by 1
  }
  println!("{:?}", nums); //  [2, 3, 4]

}



