fn find_first_x(s: String) -> Option<usize> {
  for (index, char) in s.chars().enumerate() {
    if char == 'x' {
      return Some(index);
    }
  }
  return None;
}

fn main() {
  let my_str = String::from("Success my ex!");
  let res = find_first_x(my_str);

  match res {
    Some(index) => {
      println!("The first position of 'x' is at index {}.", index);
    },
    None => println!("There id no 'x' found in the string!"),
  }
}
