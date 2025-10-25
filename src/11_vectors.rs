// // // Vectors
// // method 1 iterating for..in
// fn main() {
//   let mut vec = Vec::new();
//   vec.push(1);
//   vec.push(2);
//   vec.push(3);
//   vec.push(4);
//   vec.push(7);
//   vec.push(8);
//
//   let ans = filter_odd(vec);
//
//   println!("{:?}", ans);
// }
//
// fn filter_odd(v: Vec<i8>) -> Vec<i8> {
//   let mut new_vec = Vec::new();
//   for x in v {
//     if x % 2 != 0 {
//       new_vec.push(x);
//     }
//   }
//
//   return new_vec;
// }

// method using while
fn main() {
    let mut vec = vec![1, 2, 3, 4, 7, 8];

    filter_odd(&mut vec);
    println!("{:?} is the update", vec);
}

fn filter_odd(v: &mut Vec<i8>) {
    let mut i = 0;
    while i < v.len() {
        if v[i] % 2 == 0 {
            v.remove(i);
        } else {
            i += 1;
        }
    }
}
