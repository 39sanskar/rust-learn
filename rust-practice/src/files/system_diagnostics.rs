use std::thread;
use std::time::Instant;
use sysinfo::{System, Disks};

// =============================================
// SHOW SYSTEM INFORMATION (OS, CPU, CORES)
// =============================================

fn show_system_info() {
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("========== SYSTEM INFO ==========");
    println!("OS Name: {:?}", System::name());
    println!("OS Version: {:?}", System::os_version());
    println!("Kernel Version: {:?}", System::kernel_version());

    if let Some(cpu) = sys.cpus().get(0) {
        println!("CPU Model: {}", cpu.brand());
    }

    println!("Physical Cores: {}", System::physical_core_count().unwrap_or(0));
    println!("Logical Cores: {}", sys.cpus().len());
    println!("=================================\n");
}

// =============================================
// MEMORY + DISK USAGE
// =============================================

fn show_memory_and_disk() {
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("========== MEMORY INFO ==========");
    println!("Total Memory: {} MB", sys.total_memory() / 1024);
    println!("Used Memory:  {} MB", sys.used_memory() / 1024);

    println!("\n========== DISK INFO ==========");

    let disks = Disks::new_with_refreshed_list(); // NEW API

    for disk in disks.list() {
        println!("Disk: {}", disk.mount_point().display());
        println!("  Total: {} GB", disk.total_space() / 1_000_000_000);
        println!("  Available: {} GB", disk.available_space() / 1_000_000_000);
    }
    println!("=================================\n");
}

// =============================================
// CPU BENCHMARK (Heavy Loop)
// =============================================

fn benchmark_cpu() {
    println!("Running CPU benchmark...");

    let start = Instant::now();

    let mut x = 0u64;
    for _ in 0..2_000_000_000u64 {
        x = x.wrapping_add(1);
        x = x.wrapping_sub(1);
    }

    let duration = start.elapsed();
    println!("Benchmark finished in: {:?}\n", duration);
}

// =============================================
// MULTITHREAD BENCHMARK USING ALL CORES
// =============================================

fn spawn_max_threads() {
    let thread_count = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);

    println!("Spawning {thread_count} threads...");

    let mut handles = vec![];

    for id in 0..thread_count {
        handles.push(thread::spawn(move || {
            let mut x = 0u64;
            for _ in 0..500_000_000u64 {
                x = x.wrapping_add(1);
            }
            println!("Thread {id} completed.");
        }));
    }

    for h in handles {
        if let Err(_) = h.join() {
            println!("Error joining thread!");
        }
    }

    println!("All threads done!\n");
}

// =============================================
// MAIN CONTROLLER
// =============================================

pub fn run_system_diagnostics() {
    show_system_info();
    show_memory_and_disk();
    benchmark_cpu();
    spawn_max_threads();
}

// cargo add sysinfo
