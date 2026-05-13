use crate::common::common::{Message, SubscriberTrait};

use sdl2::mixer;

pub struct AudioSystem {
    channel: mixer::Channel,
    do_sound: mixer::Chunk,
    undo_sound: mixer::Chunk,
}

impl AudioSystem {
    pub fn new() -> Self {
        let _ = mixer::open_audio(44100, mixer::DEFAULT_FORMAT, 2, 4096);
        let do_sound = mixer::Chunk::from_file("sfx/click_on.wav").unwrap();
        let undo_sound = mixer::Chunk::from_file("sfx/click_off.wav").unwrap();
        let channel = mixer::Channel(0);
        channel.set_volume(25);

        let ret = Self {channel: mixer::Channel(0), do_sound: do_sound, undo_sound: undo_sound};
        return ret;
        
    }
}

impl SubscriberTrait for AudioSystem {
    fn update(&mut self, message: Message) {
        let _ = match message {
            Message::DropPiece(..) => self.channel.play(&self.do_sound, 0),
            Message::RedoMove =>  self.channel.play(&self.do_sound, 0),
            Message::UndoMove =>  self.channel.play(&self.undo_sound, 0),
        };
    }
}