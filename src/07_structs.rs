// // // Structs & Implementation
// // Structs
// struct User {
//   name: String,
//   email: String,
//   age: i32,
//   gender: char,
// }
//
// fn main() {
//   let user = User{
//     name: String::from("Yassin"),
//     email: String::from("yassin@email.com"),
//     age: 25,
//     gender: 'M',
//   };
//   print!("{} is a {} years old {} programmer! & \n", user.name, user.age, user.gender);
//   println!("{} is his email.", user.email);
// }

// // Implementation
// struct Shape {
//   w: u16,
//   h: u16,
// }
//
// impl Shape {
//   fn area(&self) -> u16 {
//     self.w * self.h
//   }
//
//   fn perimeter(&self) -> u16 {
//     2 * (self.w + self.h)
//   }
// }
//
// fn main() {
//   let rect = Shape{
//     w: 55,
//     h: 120,
//   };
//
//   println!("{}cm² is the area of the shape", rect.area());
//   println!("{}cm is the perimeter of the shape", rect.perimeter());
// }
