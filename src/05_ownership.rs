fn main() {
  // // // comment this out for solution 1 to work
  let s1 = String::from("Honda");
  // // error due to borrowed value already moved
  x_ownership(s1);
  println!("{}", s1); // trouble maker line!!!

  // // indecent work-around - cloning
  // x_ownership(s1.clone());
  // println!("{}", s1);

  // // solution 1 - making s1 mutable
  // let mut s1 = String::from("Honda");
  // s1 = x_ownership(s1);
  // println!("{}", s1);

  // // solution 2 - asigning another variable s2
  // let s2 = x_ownership(s1);
  // println!("{}", s2);
}

// the parameter in this function takes the value of s1 when x_ownership(v:>s1) is called in main()
fn x_ownership(v: String) {
  println!("{}", v);
}

// // solutions 1 & 2 - adding a return value to the function
// fn x_ownership(v: String) -> String {
//   println!("{}", v);
//   return v;
// }
