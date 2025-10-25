fn main() {
    let strings = find_largest('s', 'v');
    let numbers = find_largest(22, 21);

    println!("{}", strings);
    println!("{}", numbers);
}

fn find_largest<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
