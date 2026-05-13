#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum Message {
    DropPiece(i32,i32),
    RedoMove,
    UndoMove,
}

pub trait SubscriberTrait {
    fn update(&mut self, message: Message);
}

pub struct Publisher<'a>{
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
        self.messages.clear();
    }
}
