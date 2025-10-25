// // // borrowing and references
// // borrowing - multiple borrowers single owner no changing value
// // immutable references
// fn main() {
//   let str = String::from("Bananas");
//   let sub2 = &str;
//   let sub3 = &str;
//   let sub4 = &str;
//   let sub5 = &str;
//
//   println!("{}", sub2);
//   println!("{}", sub3);
//   println!("{}", sub4);
//   println!("{}", sub5);
// }

// // mutable references
// fn main() {
//   let mut s1 = String::from("Hello");
//
//   update_str(&mut s1);
//   println!("{}", s1);
// }
//
// fn update_str(c: &mut String) {
//   c.push_str(" World!");
// }

// // // Rules in borrowing[borrow_checker]
// // /* 
// // ** Rule 1
// //   ```Can not reference 2 or more mutable references at a time```
// // */
// fn main() {
//   let mut tr = String::from("Hanky");
//   let s2 = &mut tr; // first mutable reference of tr - Ok
//   let s3 = borrow_str(&mut tr); // second mutable reference of tr - Error
//
//   println!("{}", tr);
//   println!("{}", s2);
// }
//
// fn borrow_str(st: &mut String) {
//   st.push_str(" panky");
// }

// // /* 
// // ** Rule 2
// //   ```Can not reference an immutable reference after a mutable reference```
// // */
// fn main() {
//   let mut tr = String::from("Hanky");
//   let s2 = &mut tr; // mutable reference of tr - Ok
//   let s3 = &tr; // immutable reference of tr - Error
//
//   println!("{}", s2);
//   println!("{}", tr);
// }
