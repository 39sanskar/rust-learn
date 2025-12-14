// But what if you want to pass the same string over to the function? You don't want to clone it, and you want to return back ownership to the original function ?

// You can either do the following ?

pub fn ownership_example() {
  let my_string = String::from("hello, Sanskar");
  let my_string_3 = takes_ownership(my_string);
  println!("{}", my_string_3);
}

fn takes_ownership(some_string: String) -> String {
  println!("{}", some_string);
  return some_string;
}

// Ex: Rehana first boyfriend my_string, and moved on with second boyfriend some_string, and now moving back third boyfriend my_string_3 because my second boyfriend is about to die, if i would not have move on my_string_3 i would have die here with him some_string goes out of scope.
