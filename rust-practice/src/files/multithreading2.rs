use std::thread;

// Show CPU utilization by running 3 heavy CPU workloads in parallel.
// This simulates CPU stress and should push your CPU cores close to 100%.
pub fn show_cpu_utilization() {
    println!(" Starting CPU workload on 3 threads...");
    
    // Vector to store thread handles
    let mut handles = vec![];

    // Spawn 2 worker threads
    for thread_id in 1..=2 {
        let handle = thread::spawn(move || {
            println!(" Thread {thread_id} started");

            let mut counter = 0u64;

            // Heavy CPU loop: 5 billion iterations
            for _ in 0..5_000_000_000u64 {
                counter = counter.wrapping_add(1);
                counter = counter.wrapping_sub(1);
            }

            println!(" Thread {thread_id} finished");
        });

        handles.push(handle);
    }

    // Main thread also performs heavy CPU work
    println!(" Main thread started");
    let mut counter = 0u64;

    for _ in 0..5_000_000_000u64 {
        counter = counter.wrapping_add(1);
        counter = counter.wrapping_sub(1);
    }

    println!(" Main thread finished");

    // Wait for the worker threads to finish
    println!(" Waiting for all threads to complete...");

    for handle in handles {
        handle.join().expect("Thread failed!");
    }

    println!(" All threads completed. CPU workload finished!");
}
