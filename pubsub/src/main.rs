
#[derive(Debug, Copy, Clone)]
enum Message {
    ASDF,
}

pub trait SubscriberTrait {
    fn update(& mut self, message: Message);
}

struct Publisher<'a>{
    subs: Vec<&'a mut dyn SubscriberTrait>,
    messages: Vec<Message>,
}


impl<'a> Publisher<'a> {

    pub fn new() -> Self {
        return Self { subs: Vec::new(), messages: Vec::new()};
    }

    pub fn subscribe(&mut self, sub: &'a mut dyn SubscriberTrait) {
        self.subs.push(sub);
    }

    pub fn publish(&mut self, message: Message) {
        self.messages.push(message);
    }

    pub fn update(&mut self) {
        for i in 0..self.messages.len() {
            for j in 0..self.subs.len() {
                self.subs[j].update(self.messages[i]);
            }
        }
    }
}

struct Test {
    id: u32,
}

impl SubscriberTrait for Test {
    fn update(&mut self, _message: Message) {
        println!("Hola {}", self.id);
    }
}

impl Test {
    // Using this will break it
    pub fn set_id(&mut self, id: u32) {
        self.id = id;
    }

    // This will also break it :(
    pub fn print_id(&self) {
        println!("{}", self.id);
    }
}


fn main() {
    let mut t0 = Test{id: 0};
    let mut t1 = Test{id: 1};
    let mut t2 = Test{id: 2};
    let mut t3 = Test{id: 3};

    let mut publ = Publisher::new();

    publ.subscribe(&mut t0);
    publ.subscribe(&mut t1);
    publ.subscribe(&mut t2);
    publ.subscribe(&mut t3);

    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.update();

    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.publish(Message::ASDF);
    publ.update();

}
