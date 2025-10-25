// // // Enums and Implementation
// // Enum
// enum Direction {
//   North,
//   West,
//   South,
//   East,
// }
//
// fn main() {
//   let new_direction = Direction::North;
//   move_player(new_direction);
// }
//
// fn move_player(dir: Direction) {
//   // implements the enum
// }

// // Implementation
// enum Shape {
//   Circle(f32),
//   Triangle(f32, f32),
//   Square(f32),
//   Cylinder(f32, f32),
// }
//
// fn calculate_area(s: Shape) -> f32 {
//   match s {
//     Shape::Circle(radius) => 3.14 * radius * radius,
//     Shape::Triangle(height, base) => 0.5 * base * height,
//     Shape::Square(side_dim) => side_dim * side_dim,
//     Shape::Cylinder(radius, height) => 0.5 * 3.14 * radius * height,
//   }
// }
//
// fn main() {
//   let circle = Shape::Circle(7.5);
//   let triangle = Shape::Triangle(8.4, 6.00);
//   let square = Shape::Square(5.6);
//   let cylinder = Shape::Cylinder(7.5, 10.00);
//
//   let a_o_c = calculate_area(circle);
//   println!("Area of a Circle is {}", a_o_c);
//   let a_o_t = calculate_area(triangle);
//   println!("Area of a Triangle is {}", a_o_t);
//   let a_o_s = calculate_area(square);
//   println!("Area of a Square is {}", a_o_s);
//   let a_o_y = calculate_area(cylinder);
//   println!("Area of a Cylinder is {}", a_o_y);
// }
