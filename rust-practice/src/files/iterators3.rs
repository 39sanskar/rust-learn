// Consuming adapters => it consume the iterator, it does not consume the vector.

/*

- What is a Consuming Adapter?

- A consuming adapter is a method that:
- takes ownership of the iterator,
- iterates through all its items, and
- returns a final value (like sum, count, min, max, etc.).

Because it consumes the iterator, you cannot call .next() or reuse the iterator afterward.

Other Consuming Adapter:

| Adapter         | What it does                             |
| --------------- | ---------------------------------------- |
| `sum()`         | sums items                               |
| `product()`     | multiplies items                         |
| `count()`       | counts items                             |
| `max()`/`min()` | find largest/smallest                    |
| `last()`        | get last element                         |
| `nth(n)`        | get nth element (consumes items up to n) |
| `fold()`        | general reduction                        |
| `reduce()`      | like fold but without initial value      |
| `for_each()`    | execute closure for each item            |

*/
pub fn consuming_adapters() {
  let v1 = vec![1, 2, 3]; // this is a vector

  let v1_iter = v1.iter(); // this is an iterator.

  let total: i32 = v1_iter.sum(); 
  // v1_iter its ownership move towords the sum function.
  // consuming adapters , so you cant use the  v1_iter  any more.

  println!("total is {}", total);
  println!("-----------------")

//   let sum2: i32 = v1_iter.sum();  // v1_iter can't be used again.
}


// Iterator Adaptors => are methods defined on the Iterator trait that don't consume the iterator. Instead, they produce different iterators by chaning some aspect of the original iterator.

/*

- Iterator Adapters (Transforming Iterators)

- Iterator adapters:
- do NOT consume the original iterator (unless combined with consuming methods like sum, collect, etc.)
- return a new iterator
- allow lazy evaluation (nothing executes until a consuming adapter runs)

Key Idea Summary

| Adapter      | Meaning                   |
| ------------ | ------------------------- |
| `map`        | Transform items           |
| `filter`     | Keep some items           |
| `filter_map` | Filter + transform        |
| `take`       | First N items             |
| `skip`       | Ignore first N items      |
| `enumerate`  | Adds index                |
| `chain`      | Join iterators            |
| `zip`        | Pair elements             |
| `rev`        | Reverse                   |
| `flatten`    | Flatten nested structures |

*/

pub fn iterator_adapters() {
  let v1 = vec![1, 2, 3];
  let v1_iter = v1.iter();

  let v1_iter2 = v1_iter.map(|x| x + 1); // take  x  as an input return x + 1 and return a new iterator v1_iter2 

  for i in v1_iter2 {
    println!("{}", i);
  }

  println!("{:?}", v1); // Original vector.
  println!("-----------------")
}


// filter => filter some values from the original vector.

pub fn iterator_adapters1() {
  let v1 = vec![1, 2, 3];
  let v1_iter = v1.iter();

  let v1_iter2 = v1_iter.filter(|x| *x % 2 == 0);

  for i in v1_iter2 {
    println!("{}", i);
  }
  println!("{:?}", v1);

  println!("-----------------")
}


// Assignment- Write the logic to first filter all odd values then double each value and create a new vector.

fn filter_and_map(v: Vec<i32>) -> Vec<i32> {
  let new_iter = v.iter().filter(|x| *x % 2 == 1).map(|x| x * 2);
  let new_vec: Vec<i32> = new_iter.collect(); // it collects all the value and convert into the vactors.
  return new_vec;
}

pub fn show_filter_map() {
  let v1: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
  let ans = filter_and_map(v1);
  println!("{:?}", ans);
}
