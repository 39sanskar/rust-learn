use std::thread;

// this code doesn't compile Because v could go out of scope before the thread starts.
// fn main() {
//   let v = vec![1, 2, 3];

//   let handle = thread::spawn(|| {
//     println!("Here's a vector: {v:?}");
//   });

//   handle.join().unwrap();
// }



// This code does compile Because we move v to spawned thread, it can not be used in the main thread anymore.

pub fn show_thread() {
  let v = vec![1, 2, 3];

  let handle = thread::spawn(move || {
    println!("Here's a vector: {v:?}");
  });
  handle.join().unwrap();
}
