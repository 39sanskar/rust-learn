pub fn memory_example() {
  stack_fn();  // Call the function that uses stack memory
  heap_fn();   // Call the function that uses heap memory

  update_string(); // Call the function that changes size of variable at runtime
                   // Demonstrates resizing heap data at runtime
}

fn stack_fn() {
  // Declare a few integers on the stack
  // Integers are stored directly on the stack
  let a = 10;
  let b = 20;
  let c = a + b;
  println!("Stack function: The sum of {} {} is {}", a, b, c);
}

fn heap_fn() {
  // Create a string, which is allocated on the heap

  // Strings allocate their data on the heap
  let s1 = String::from("Hello");
  let s2 = String::from("World");

  // `format!` constructs a new owned String
  let combined = format!("{} {}", s1, s2);

  println!("Heap function: Combined string is '{}'", combined);
}

fn update_string() {
  // Start with a base string on the heap
  // A mutable heap-allocated string
  let mut s = String::from("Initial string");

  println!("Before update: {}", s);
  println!("Capacity: {}, Length: {}, pointer: {:p}", s.capacity(), s.len(), s.as_ptr());

  // Append some text to the string
  // Modify the string — may cause reallocation on the heap
  s.push_str(" and some additional text");
  println!("Capacity: {}, Length: {}, pointer: {:p}", s.capacity(), s.len(), s.as_ptr());
  println!("After update: {}", s);
}
