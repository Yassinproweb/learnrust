fn main() {
    let slices = String::from("Katungi Yassin");
    let mut index = 0;

    for i in slices.chars() {
        if i == 's' {
            break;
        }
        index = index + 1;
    }
    let ans = &slices[0..index];
    println!("{:?}", ans);
}
