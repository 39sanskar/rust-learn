struct User<'a> {
  name: &'a str,
}

pub fn show_struct_with_lifetime() {
  let name = String::from("Sanskar");
  let user = User { name: &name };
  // How will you know, how long the user is going to be valid. if user is a Struct which has a reference inside their be a relationship between lifetime of a user and the lifetime of the  variables that you have inside that exist on the heap.
  // if you ever have a references over here ( &name ) then the reference of user is sort of tide to reference of this, if name goes out of scope then user should goes out of scope. User should also become invalid.
  // which is why you have to describe a relationship over here between the lifetime of the struct and the lifetime of any variable is a reference.
  println!("The name of the user is {}", user.name);
}
