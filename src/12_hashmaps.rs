// // HashMaps
use std::collections::HashMap;
//
// fn main() {
//   let mut hmap = HashMap::new();
//
//   hmap.insert(String::from("power-on"), 1);
//   hmap.insert(String::from("power-off"), 0);
//   hmap.insert(String::from("restart"), 10);
//   hmap.insert(String::from("sleep"), -1);
//   hmap.insert(String::from("reset"), -10);
//
//   println!("{:?}", hmap);
//   let first_activity = hmap.get("power-on");
//
//   match first_activity {
//     Some(signal) => println!("Signal is: {}", signal),
//     None => println!("No signal from the user!!!"),
//   }
// }

// Iterating through a HashMap
fn main() {
  let arg_vec = vec![(String::from("power-on"), 1), (String::from("power-off"), 0), (String::from("restart"), 10), (String::from("sleep"), -1), (String::from("reset"), -10)];
  let my_map = vec_to_hm(arg_vec);

  println!("{:?}", my_map);
}

fn vec_to_hm(vec: Vec<(String, i8)>) -> HashMap<String, i8> {
  let mut hm = HashMap::new();

  for (key, value) in vec {
    hm.insert(key, value);
  }

  return hm;
}
