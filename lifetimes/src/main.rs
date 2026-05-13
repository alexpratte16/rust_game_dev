
/* Bad
struct Person<'a> {
    name: String,
    friend: Option<&'a Person<'a>>,
}

impl<'a> Person<'a> {

    fn make_friends_with(&mut self, other: Option<&'a Person>) {
        self.friend = other;
    }

    fn print(&self) {
        println!("{} is friends with {}", self.name, self.friend.unwrap().name);
    }
}

fn main() {
    let mut alice = Person {
        name: "Alice".to_string(),
        friend: None,
    };

    let mut bob = Person {
        name: "Bob".to_string(),
        friend: None,
    };

    alice.make_friends_with(Some(&bob));
    bob.make_friends_with(Some(&alice));
}

*/

struct Person {
    name: String,
}

struct Friendship<'a> {
    person_a: &'a Person,
    person_b: &'a Person,
}

impl<'a> Friendship<'a> {
    fn print(&self) {
        println!("{} is friends with {}", self.person_a.name, self.person_b.name);
    }
}

fn main() {
    let alice = Person {
        name: "Alice".to_string(),
    };

    let bob = Person {
        name: "Bob".to_string(),
    };

    let a_b_friendship = Friendship {
        person_a: &alice,
        person_b: &bob,
    };

    a_b_friendship.print();
}