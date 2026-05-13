use std::cmp::min;

use sdl2::image::LoadTexture;
use sdl2::rect;
use sdl2::rect::Rect;
use sdl2::pixels::Color;
use sdl2::render::Canvas;
use sdl2::render::TextureCreator;
use sdl2::video::Window;
use sdl2::render::Texture;
use sdl2::video::WindowContext;
use sdl2::ttf;

use crate::model::game::GamePhase;
use crate::model::game::{BoardPiece, BoardType, NUM_COLS, NUM_ROWS};

use std::marker::PhantomData;

pub struct Renderer<'a> {
    pub screen_area: Rect,
    pub clear_color: Color,
    canvas: &'a mut Canvas<Window>,
    phantom: PhantomData<&'a i32>,
    texture_loader: &'a TextureCreator<WindowContext>,
    ttf_context: &'a ttf::Sdl2TtfContext,
}

const BUFFER_SIZE: f32 = 0.05;

impl<'a> Renderer<'a> {

    pub fn new(can: &'a mut Canvas<Window>, screen_width: u32, screen_height: u32, texture_loader: &'a TextureCreator<WindowContext>, ttf: &'a ttf::Sdl2TtfContext) -> Self {
        return Self {
            canvas: can,
            screen_area: Rect::new(0, 0, screen_width, screen_height),
            clear_color: Color::RGB(64, 192, 255),
            phantom: PhantomData,
            texture_loader: texture_loader,
            ttf_context: ttf,
        };
    }

    pub fn get_click_idx(&self, x: i32, y: i32) -> (usize, usize){
        // These are calculated multiple times, should be a member
        let buffer_width = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
        let buffer_height = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
         
        let col_spacing: i32 = (self.screen_area.w - buffer_width*2) / NUM_COLS as i32;
        let row_spacing: i32 = (self.screen_area.h - buffer_height*2) / NUM_ROWS as i32;

        let row: usize = ((x - buffer_width) / col_spacing).try_into().unwrap();
        let col: usize = ((y - buffer_width) / row_spacing).try_into().unwrap();

        return (row, col);
    }

    fn draw_lines(&mut self) {
        
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));

        let buffer_width = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
        let buffer_height = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
         
        let col_spacing: i32 = (self.screen_area.w - buffer_width*2) / NUM_COLS as i32;

        for col in 0..NUM_COLS as i32+1 {
            let y_start = buffer_height;
            let y_end = self.screen_area.h - buffer_height;

            let x_start = col*col_spacing + buffer_width;
            let x_end = col*col_spacing + buffer_width;

            self.canvas.draw_line((x_start, y_start), (x_end, y_end)).unwrap();
        }
        
        let row_spacing: i32 = (self.screen_area.h - buffer_height*2) / NUM_ROWS as i32;

        for row in 0..NUM_ROWS as i32+1 {
            let x_start = buffer_width;
            let x_end = self.screen_area.w - buffer_width;

            let y_start = row*row_spacing + buffer_height;
            let y_end =  row*row_spacing + buffer_height;

            self.canvas.draw_line((x_start, y_start), (x_end, y_end)).unwrap();
        }
        

    }

    fn draw_piece(&mut self, row: usize, col: usize, src_rect: &rect::Rect, texture: &Texture<'_> ) {
        // These are calculated multiple times, should be a member
        let buffer_width = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
        let buffer_height = (self.screen_area.w as f32 * BUFFER_SIZE) as i32;
         
        let col_spacing: i32 = (self.screen_area.w - buffer_width*2) / NUM_COLS as i32;
        let row_spacing: i32 = (self.screen_area.h - buffer_height*2) / NUM_ROWS as i32;

        let square_size: u32 = ((min(col_spacing, row_spacing) * 3) / 4).try_into().unwrap() ;

        let start_x: i32 = col as i32 * col_spacing + buffer_width + (col_spacing - square_size as i32)/2;
        let start_y: i32 = row as i32 * row_spacing + buffer_height + (row_spacing - square_size as i32)/2;

        let dst_rect = sdl2::rect::Rect::new(start_x, start_y, square_size, square_size);

        let _ = self.canvas.copy(texture, *src_rect, dst_rect);
    }

    fn draw_pieces(&mut self, board: [[BoardPiece; 5]; 5]) {

        let mut row_cnt: usize = 0;
        let mut col_cnt;

        // It is really annoying that we have to load the texture every time :(
        let pieces = self.texture_loader.load_texture("img/pieces.png").unwrap();

        let image_attributes = pieces.query();
        // Crate a rectangle we can use to move about the image.
        let black_rect = Rect::new(
            0, 
            (image_attributes.height/2) as i32, 
            image_attributes.width/2,
            image_attributes.height/2,
        );

        let red_rect = Rect::new(
            (image_attributes.width/2) as i32, 
            0,
            image_attributes.width/2,
            image_attributes.height/2,
        );

        for row in board {
            col_cnt = 0;
            for piece in row {
                match piece {
                    BoardPiece::Black =>  self.draw_piece(row_cnt, col_cnt, &black_rect, &pieces),
                    BoardPiece::Red => self.draw_piece(row_cnt, col_cnt, &red_rect, &pieces),
                    BoardPiece::None => {},
                }
                col_cnt += 1;
            }
            row_cnt += 1;
        }

    }

    fn draw_text(&mut self, text: String, size: u16, rect: Rect) {
        let font = self.ttf_context.load_font("font/Wanted M54.ttf", size).unwrap();

        let partial_rendering = font.render(&text);

        let text_surface = partial_rendering.shaded(Color::RGB(0, 0, 0), self.clear_color).unwrap();

        let text_texture  = self.texture_loader.create_texture_from_surface(text_surface).unwrap();

        let _ = self.canvas.copy(&text_texture, None, rect).unwrap();
    }

    fn draw_status(&mut self, phase: GamePhase, player: BoardPiece) {
        let current_player_text = format!("Current Player : {:?}", player);
        let current_player_size = 16;
        let current_player_rect = Rect::new(0, 0, (self.screen_area.w/5) as u32, (self.screen_area.h/30) as u32);

        self.draw_text(current_player_text, current_player_size, current_player_rect);

        let current_phase_text = format!("Current Phase : {:?}", phase);
        let current_phase_size = 16;
        let current_phase_rect = Rect::new(0, current_player_rect.h, (self.screen_area.w/5) as u32, (self.screen_area.h/30) as u32);

        self.draw_text(current_phase_text, current_phase_size, current_phase_rect);
    }

    fn draw_win_screen(&mut self, player: BoardPiece,) {
        let current_player_text = format!("{:?} Wins!", player.swap());
        let current_player_size = 16;
        let current_player_rect = Rect::new(0, 0, (self.screen_area.w/5) as u32, (self.screen_area.h/30) as u32);

        self.draw_text(current_player_text, current_player_size, current_player_rect);
    }

    pub fn render(&mut self, board: BoardType, phase: GamePhase, player: BoardPiece, won: bool) {
        self.canvas.set_draw_color(self.clear_color);
        self.canvas.fill_rect(self.screen_area).unwrap_or_default();
        
        if won {
            self.draw_win_screen(player);
        } else {
            self.draw_lines();

            self.draw_pieces(board);

            self.draw_status(phase, player);

        }

        self.canvas.present();

        
    }
}

