// // // Iterators
// // iter - immutable iterator
// fn main() {
//   let vec = vec![1, 2, 3, 4, 5];
//   let v_iter = vec.iter();
//
//   for val in v_iter {
//     println!("Got: {}", val);
//   }
// }

// // iter_mut - mutable iterator -- using for loop
// fn main() {
//   let mut vec = vec![2, 3, 4, 5, 6, 7];
//   let v_iter = vec.iter_mut();
//
//   for val in v_iter {
//     *val = *val + 3;
//   }
//
//   println!("{:?}", vec);
// }

// // iter.next
// fn main() {
//   let vec = vec![2, 3, 4, 5, 6, 7];
//   let mut v_iter = vec.iter();
//
//   while let Some(val) = v_iter.next() {
//     println!("{}", val);
//   }
//
//   println!("{:?}", vec);
// }

// // into_iter - this takes ownership of the iterator
// // this is similar to a regular for loop
// fn main() {
//   let vec = vec![2,3,4,5,6,7];
//
//   let v_iter = vec.into_iter();
//
//   for val in v_iter {
//     println!("{}", val);
//   }
// }

// // iterator functions - .sum(): takes ownership of the iterator
// fn main() {
//   let vec = vec![3, 5, 6, 8, 19, 22, 35];
//   let v_iter = vec.iter();
//
//   let sum: i16 = v_iter.sum();
//
//   println!("{} is the sum of vector values", sum);
// }

// // .map() iterator adaptor
// fn main() {
//   let vec = vec![2,3,4,5,6,7];
//   let v_iter = vec.iter();
//   let v2_iter = v_iter.map(|x| x * x);
//
//   for val in v2_iter {
//     println!("{}", val);
//   }
// }

// // .filter() iterator adaptor
// fn main() {
//   let vec = vec![2,3,4,5,6,7];
//   let v_iter = vec.iter();
//   let v2_iter = v_iter.filter(|x| **x % 2 != 0);
//
//   for val in v2_iter {
//     println!("{}", val);
//   }
// }

// // // Assignment
// // Amarture solution
// fn main() {
//   let vec = vec![2,3,4,5,6,7];
//   let v_iter = vec.iter();
//   let mut v2_iter = v_iter.filter(|x| **x % 2 != 0).map(|x| x * 2);
//
//   let mut new_vec = Vec::new();
//
//   while let Some(val) = v2_iter.next() {
//     new_vec.push(val);
//   }
//
//   println!("{:?}", new_vec);
// }

// Rustacean solution
fn main() {
    let vec = vec![5, 6, 7, 8, 9, 10, 11, 17];
    let v_iter = vec.iter().filter(|x| **x % 2 == 0).map(|x| x / 2);
    let new_vec: Vec<i8> = v_iter.collect();

    println!("{:?}", new_vec);
}
