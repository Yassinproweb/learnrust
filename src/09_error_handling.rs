use std::fs;

fn main() {
  let res = fs::read_to_string("08_enums.rs");

  match res {
    Ok(content) => {
      println!("File content is:\n {}", content);
    },
    Err(err) => {
      println!("Error: {}", err);
    },
  }

  println!("End of process...");
}
