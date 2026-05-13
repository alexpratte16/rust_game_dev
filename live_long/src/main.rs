use std::marker::PhantomData;

pub struct Renderer<'a> {
    phantom: PhantomData<&'a i32>,
}

impl<'a> Renderer<'a> {

    pub fn new() -> Self {
        return Self {
            phantom: PhantomData
        };
    }
}

pub struct GameState<'a> {
    renderer: &'a mut Renderer<'a>,
}

impl<'a> GameState<'a> {
    pub fn new(ren: &'a mut Renderer<'a>) -> Self {
        return GameState {
            renderer: ren,
        };
    }
}

fn main() {
    let mut rend = Renderer::new();
    let mut state = GameState::new(&mut rend);

}
