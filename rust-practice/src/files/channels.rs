// Can you write the code that finds the sum from 1 - 10^8 ?

// Use threads to make sure that you use all the cores of your machine.

// Remember the name says multiple producer single consumer.

use std::sync::mpsc;
use std::thread;

pub fn show_sum() {
    let (tx, rx) = mpsc::channel();

    let total_threads = 10;
    let n: u64 = 100_000_000;
    let chunk_size = n / total_threads as u64;

    // Spawn worker threads
    for i in 0..total_threads {
        let producer = tx.clone();
        thread::spawn(move || {
          let start = i as u64 * chunk_size + 1;
          let end = if i == total_threads - 1 {
            n + 1              // last thread covers remaining
          } else {
            start + chunk_size
          };

          let mut local_sum: u64 = 0;

          for num in start..end {
            local_sum += num;
          }

          // Safe send 
          if let Err(e) = producer.send(local_sum) {
            eprintln!("Error sending from thread {}: {}", i, e);
          }
      });
    }

    drop(tx); // Important: tells receiver no more messages will come
    // the problem is receiver doesn't know all the producer have finished. 
    // So, explictely drop this tx variable.

    // Collect partial sums
    let mut final_sum: u64 = 0;
    for received_sum in rx {
        final_sum += received_sum;
    }

    println!("Final sum = {}", final_sum);
}
