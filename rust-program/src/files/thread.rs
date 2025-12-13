use std::thread;

/* 

pub fn show_thread() {
  thread::spawn(|| {
    let mut c = 0;
    for _i in 0..500000000 {
      for _j in 0..500000000 {
        c = c + 1;
        c = c - 1;
      }
    }
  });

  thread::spawn(|| {
    let mut c = 0;
    for _i in 0..500000000 {
      for _j in 0..500000000 {
        c = c + 1;
        c = c -1;
      }
    }
  });

  let mut c = 0;
  for i in 0..500000000 {
    for _j in 0..500000000 {
      c = c + 1;
      c = c - 1;
      println!("hi from spawned thread {}", i);
    }
  }
}

// Your loops are INSANELY large
// 500 billion × 500 billion = impossible


*/


pub fn show_thread() {
    let t1 = thread::spawn(|| {
        for i in 0..5 {
            println!("from thread 1: {}", i);
        }
    });

    let t2 = thread::spawn(|| {
        for i in 0..5 {
            println!("from thread 2: {}", i);
        }
    });

    for i in 0..5 {
        println!("from main: {}", i);
    }

    t1.join().unwrap();
    t2.join().unwrap();
}
