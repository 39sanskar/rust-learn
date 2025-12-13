use std::io;
use std::sync::mpsc;
use std::thread;

pub fn show_mpsc() {
    // ---------- read n from the user ----------
    println!("Enter the maximum number n to sum (0 to n inclusive):");

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        eprintln!("Failed to read input.");
        return;
    }

    let n: u64 = match input.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid number. Please enter a positive integer.");
            return;
        }
    };

    // ---------- configuration ----------
    let total_threads = 10;
    let chunk_size = n / total_threads as u64;

    let (tx, rx) = mpsc::channel();

    // ---------- spawn threads ----------
    for i in 0..total_threads {
        let producer = tx.clone();

        thread::spawn(move || {
            let start = i as u64 * chunk_size;
            let end = if i == total_threads - 1 {
                n   // last thread goes up to n
            } else {
                start + chunk_size - 1
            };

            // O(1) arithmetic sum formula for [start, end]
            let local_sum = (start as u128 + end as u128) * (end as u128 - start as u128 + 1) / 2;

            let _ = producer.send(local_sum);
        });
    }

    drop(tx); // close the channel so receiver knows when all threads are done

    // ---------- collect results ----------
    let mut final_sum: u128 = 0;
    for received_sum in rx {
        final_sum += received_sum;
    }

    println!("Final sum = {}", final_sum);

    // ---------- verification ----------
    let expected = n as u128 * (n as u128 + 1) / 2;
    println!("Expected  = {}", expected);

    if final_sum == expected {
        println!("Result is CORRECT.");
    } else {
        println!("Result is INCORRECT.");
    }
}
