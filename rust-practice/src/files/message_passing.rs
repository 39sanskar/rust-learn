use std::sync::mpsc;
use std::thread;

// mpsc => multiple producer single consumer.
pub fn show_passing() {
  let (tx, rx) = mpsc::channel();

  thread::spawn(move || {
    let val = String::from("hi");
    tx.send(val).unwrap();
  });

  let received = rx.recv().unwrap();
  println!("Got: {received}");

}

// unwrap => whenever you have a result and you know it will return an error, you know this is the only branch it will taken  or you dont care it if it does not take this branch or their was an error. i am ok with the thread panic , then you can simply unwrap that value.

/*

- What is unwrap()?
- unwrap() is a method used on Option<T> and Result<T, E> values.
It means:
- Give me the inside value.
- If there is no value, panic and crash the program.

*/

// Another way to send the message 
pub fn show_passing1() {
  let (tx, rx) = mpsc::channel();

  thread::spawn(move || {
    let val = String::from("hi, hello");
    if let Err(e) = tx.send(val) {
      println!("Failed to send message: {}", e);
    }
  });

  if let Ok(received) = rx.recv() {
    println!("Got: {}", received);
  } else {
    println!("Failed to receive message")
  }
}
