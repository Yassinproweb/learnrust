use std::collections::HashMap;

fn main() {
    let vec = vec![(String::from("Katungi"), 24), (String::from("Rust"), 33)];

    let hmap = vec_to_hmap(vec);

    let h_iter = hmap.iter();

    let mut vhash = Vec::new();

    for val in h_iter {
        vhash.push(val);
    }

    println!("{:?}", vhash);
}

fn vec_to_hmap(vec: Vec<(String, i8)>) -> HashMap<String, i8> {
    let mut hm = HashMap::new();

    for (key, val) in vec {
        hm.insert(key, val);
    }

    return hm;
}
