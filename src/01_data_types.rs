fn main() {
  // // // primitive data types
  // // integers
  // let a: i32 = 77;
  // let b: u64 = 990;
  //
  // println!("This is a signed int: {}", a);
  // println!("This is an unsigned int: {}", b);
  //
  // // floats
  //  let x: f32 = 7.980;
  //  let y: f32 = 77.0;
  //  let z: f32 = x + y;
  //  println!("The sum of {} + {} = {}", x, y, z);
  //
  // // booleans
  //  let is_married: bool = false;
  //  println!("He is 25 and is married! {}", is_married);
  //
  // // char
  //  let boy: char = 'M';
  //  let girl: char = 'F';
  //  println!("You're either a {} or a {}", boy, girl);
  //
  // // // compound data types
  // // Arrays
  // let books: [i32; 7] = [1, 3, 7, 9, 21, 37, 91];
  // println!("Books Array: {:?}", books);
  //
  // // Slices
  // let store: &[char] = &['Q', 'I', 'R', 'T', 'A', 'P'];
  // println!("The store is ranking in: {:?}", store);
  //
  // let shop: &[&String] = &[&"food".to_string(), &"utensils".to_string(), &"spices".to_string(), &"drinks".to_string()];
  // println!("The shop sells: {:?}", shop);
  //
  // // Tuples
  // let my_tuple: (&str, i32, bool, char, [i32; 4]) = ("Katungi", 25, false, 'M', [77, 87, 90, 100]);
  // println!("This is tuple: {:?}", my_tuple);
  
  // // // Strings & String Slices
  // // Strings - they're stored on the HEAP and arw mutable
  // let mut cry: String = String::from("Help, ");
  // cry.push_str("please!!!");
  // println!("The lady cried: {}", cry);

  // // String Slices
  // let string: String = String::from("Hello, Rustacean!");
  // let str_slice: &str = &string;
  // println!("SLICE: {}", str_slice);
}
