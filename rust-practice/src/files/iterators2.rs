
// The IntoIterator trait is used to convert a collection into an iterator that takes ownership of the collection.

// useful when

// 1. You no longer need the original collection
// 2. When you need to squeeze performance benefits by transferring ownership (avoiding references).

pub fn show_intoiter() {
  let nums = vec![1, 2, 3];
  let iter = nums.into_iter(); // it consumes the vectors.

  for value in iter {
    println!("{}", value);
  }
//   println!("{:?}", nums); // if using into_iter then  you don't have access to original vector. 

}

