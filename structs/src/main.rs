struct Person {
    name : String,
    height : f32,
    age : i32,
    weight : f32,
    friend: String,
}

impl Person {
    fn declare_friend(&self, descriptor: String) {
        println!("{} is {} friends with {}", self.name, descriptor, self.friend);
    }
}

fn main() {
    let bob = Person {
        name : String::from("Bob"),
        height : 197.0,
        age : 32,
        weight : 100.3,
        friend: String::from("Alice"),
    };

    bob.declare_friend(String::from("good"));
}
