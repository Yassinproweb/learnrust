fn main() {
  let names = String::from("Katungi Yassin");
  println!("{}", names);

  let char = names.chars().nth(0);

  // match char {
  //   Some(c) => println!("{}", c),
  //   None => println!("There is no character at the 100th index!¿?"),
  // }

  println!("char {}", char.unwrap());
}
