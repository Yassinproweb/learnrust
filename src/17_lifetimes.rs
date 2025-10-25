//// Lifetimes
//fn main() {
//    let ans;
//
//    let str1 = String::from("Asndering");
//    // changing it's scope will remove the error and increase the lifetime of str2
//    {
//        let str2 = String::from("Stuinger");
//
//        ans = larger(&str1, &str2);
//    }
//    println!("{}", ans);
//}
//
////fn larger(a: &str, b: &str) -> &str {
////    if a.len() > b.len() { a } else { b }
////}
//
//fn larger<'a>(a: &'a str, b: &'a str) -> &'a str {
//    if a.len() > b.len() { a } else { b }
//}
//
// lifetimes structs
struct User<'a> {
    name: &'a str,
}

fn main() {
    let user;
    let name = String::from("Katungi Yassin");
    user = User { name: &name };

    println!("{}", user.name);
}
