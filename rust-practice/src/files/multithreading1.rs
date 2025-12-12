use std::thread;
use std::time::Duration;

pub fn show_multithread() {
  let _sum = 0;
  let handle = thread::spawn(|| {
    for i in 1..10 {
      println!("hi number {i} from the spawned thread!");
      thread::sleep(Duration::from_millis(1));
    }
  });

  handle.join().unwrap();
  // Awaiting the thread to finish Before the iteration on the main thread.
  for i in 1..5 {
    println!("hi number {i} from the main thread!");
    thread::sleep(Duration::from_millis(1));
  }
}
