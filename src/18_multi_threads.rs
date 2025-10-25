//// Multi-Threading in Rust
//// threads
//use std::thread;
//
//fn main() {
//    thread::spawn(|| {
//        for i in 0..11 {
//            println!("Hello {} from the spawned thread.", i)
//        }
//    });
//
//    for c in 0..23 {
//        println!("Hello {} from main thread.", c)
//    }
//}

//use std::thread;
//
//fn main() {
//    let s = 7;
//
//    {
//        let v = vec![3, 4, 5, 56];
//
//        //// the error in the code.
//        //thread::spawn(|| {
//        //    println!("{:?}", v);
//        //});
//
//        // we use the move keyword to remove the error
//        thread::spawn(move || {
//            println!("{:?}", v);
//        });
//    }
//
//    println!("{}", s);
//}

use std::{sync::mpsc, thread};

//// channels
//fn main() {
//    let (tx, rx) = mpsc::channel();
//
//    thread::spawn(move || {
//        let msg = String::from("My message through a channel.");
//        tx.send(msg).unwrap();
//    });
//
//    let receiver = rx.recv().unwrap();
//    println!("We received: -> {receiver}");
//}

fn main() {
    let (tx, rx) = mpsc::channel();

    for i in 0..2 {
        let mut sum: u64 = 0;
        let pdx = tx.clone();
        thread::spawn(move || {
            for j in 0..5 {
                sum = sum + (i * 10 + j);
            }
            pdx.send(sum).unwrap();
        });
    }
    drop(tx);

    let mut ans = 0;
    for v in rx {
        ans = ans + v;
    }
    println!("Ans is {}", ans);
}
