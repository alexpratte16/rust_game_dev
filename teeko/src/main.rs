use sdl2::{event::Event};

mod view;
use view::board_view::Renderer;

mod model;
use model::game::GameState;

mod common;
use common::common::{Message, Publisher};

mod audio;
use audio::audio::AudioSystem;

use crate::model::game::make_blank_board;

fn main() {
    let screen_width: u32 = 800;
    let screen_height: u32 = 600;

    let sdl_context = sdl2::init().unwrap();

    let video_subsystem = sdl_context.video().unwrap();

    // .expect returns success type but panics if there is an error.
    let window = video_subsystem.window("Rust!", screen_width, screen_height)
        .position_centered()
        .build()
        .expect("failed to build window");

    // Create canvas
    let mut canvas = window.into_canvas().build().unwrap();

    let mut event_publisher = Publisher::new();

    let mut audio_system = AudioSystem::new();
    event_publisher.subscribe(&mut audio_system);

    // Create texture loader for images
    let texture_loader = canvas.texture_creator();
    let ttf_context = sdl2::ttf::init().unwrap();
    let mut renderer: Renderer = Renderer::new(&mut canvas, screen_width, screen_height, &texture_loader, &ttf_context);
    // Render blank board before we lose the reference to the renderer.
    renderer.render(make_blank_board(), model::game::GamePhase::Drop, model::game::BoardPiece::Black, false);

    let mut state = GameState::new(&mut renderer);
    event_publisher.subscribe(&mut state);

    let mut running: bool = true;

    let mut event_queue: sdl2::EventPump = sdl_context.event_pump().unwrap();

    while running {
        for event in event_queue.poll_iter() {
            match event {
                Event::Quit {..} => {
                    running = false;
                },

                Event::MouseButtonDown {x, y , ..} => {
                    event_publisher.publish(Message::DropPiece(x, y));
                }

                Event::KeyDown { keycode, .. } => {
                    match keycode.unwrap() {
                        sdl2::keyboard::Keycode::U => {
                            event_publisher.publish(Message::UndoMove);
                        }
                        sdl2::keyboard::Keycode::R => {
                            event_publisher.publish(Message::RedoMove);
                        }
                        _ => {

                        }
                    }
                }
                _ => ()
            }
            event_publisher.update();
        }
    }

    println!("Everything worked!");
}
