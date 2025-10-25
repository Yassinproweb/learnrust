//// // Traits and Implemantation
//// Traits
//trait Detail {
//    fn details(&self) -> String;
//}
//
//struct User {
//    name: String,
//    gender: char,
//}
//
//impl Detail for User {
//    fn details(&self) -> String {
//        return format!("{} is a brown {} teacher.", self.name, self.gender);
//    }
//}
//
//fn main() {
//    let user = User {
//        name: String::from("Shadiah"),
//        gender: 'F',
//    };
//
//    println!("{}", user.details());
//}

// Traits as parameters
trait Detail {
    fn details(&self) -> String {
        format!("Hi there!")
    }
}

struct User {
    name: String,
    age: i8,
}

struct Find;

impl Detail for User {
    fn details(&self) -> String {
        format!("{} is {} years old.", self.name, self.age)
    }
}
impl Detail for Find {}

fn notify(t: impl Detail) {
    println!(
        "{} is the Implemantation of the struct's trait!",
        t.details()
    );
}

fn main() {
    let user = User {
        name: String::from("Yassin"),
        age: 25,
    };
    let f = Find {};
    notify(f);
    notify(user);
}
