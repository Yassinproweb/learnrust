fn main() {
  stack_fn();
  heap_fn();
  update_fn();
}

fn stack_fn() {
  let a = 7;
  let b = 9;
  let c = a + b;
  println!("Stack mem: {}", c);
}

fn heap_fn() {
  let name1 = String::from("Katungi");
  let name2 = String::from(" Yassin");
  let conjoined = format!("{}{}", name1, name2);
  println!("Heap mem: {}", conjoined);
}

fn update_fn() {
  let mut these = String::from("This is a string to be stored in the heap!");
  println!("Before alteration: {}", these);
  println!("Capacity: {}, Length: {}, Pointer: {:p}", these.capacity(), these.len(), these.as_ptr());

  for _ in 0..47 {
    these.push_str(" and soon text will be added on it!");
    println!("Capacity: {}, Length: {}, Pointer: {:p}", these.capacity(), these.len(), these.as_ptr());
  }
}
