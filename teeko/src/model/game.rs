use crate::common::common::{Message, SubscriberTrait};

use crate::view::board_view::Renderer;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BoardPiece {
    None,
    Red,
    Black,
}

impl BoardPiece {
    pub fn swap(&self) -> BoardPiece {
        match self {
            BoardPiece::Red => return BoardPiece::Black,
            BoardPiece::Black => return BoardPiece::Red,
            BoardPiece::None => return BoardPiece::None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum GamePhase {
    Drop,
    Move0,
    Move1,
}

pub const NUM_ROWS: usize = 5;
pub const NUM_COLS: usize = 5;

pub type BoardType = [[BoardPiece; NUM_COLS]; NUM_ROWS];

pub fn make_blank_board() -> [[BoardPiece; 5]; 5] {
    return [[BoardPiece::None; NUM_COLS]; NUM_ROWS];
} 

fn rotate(input_board: &BoardType, output_board: &mut BoardType) {
    for i in 0..input_board.len() {
        for j in 0..input_board[i].len() {
            output_board[j][i] = input_board[input_board.len()-1-i][j];
        }
    }
}

pub struct GameState<'a> {
    board: [[BoardPiece; 5]; 5],
    current_player: BoardPiece,
    pieces_dropped: [i32; 2],
    renderer: &'a mut Renderer<'a>,
    history: Vec<Box<dyn CommandTrait>>,
    next_pos: usize,
    phase: GamePhase,
}

impl<'a> GameState<'a> {
    fn check_win_diags(&self, board: BoardType) -> bool {
        let pieces_to_win = 4;
        for i in 0..NUM_COLS-pieces_to_win+1 {
            for j in 0..NUM_ROWS-pieces_to_win+1 {
                // Judge not, lest ye be judged -Da bible
                if  board[i+0][j+0] == board[i+1][j+1] && board[i+0][j+0] != BoardPiece::None &&
                    board[i+1][j+1] == board[i+2][j+2] && board[i+1][j+1] != BoardPiece::None &&
                    board[i+2][j+2] == board[i+3][j+3] && board[i+2][j+2] != BoardPiece::None &&
                    board[i+3][j+3] != BoardPiece::None {
                        return true;
                    }
            }
        }
        return false;
    }

    fn check_win_rows(&self, board: BoardType) -> bool {
        let pieces_to_win = 4;
        for i in 0..NUM_COLS {
            for j in 0..NUM_ROWS-pieces_to_win+1 {
                // Judge not, lest ye be judged -Da bible
                if  board[i][j+0] == board[i][j+1] && board[i][j+0] != BoardPiece::None &&
                    board[i][j+1] == board[i][j+2] && board[i][j+1] != BoardPiece::None &&
                    board[i][j+2] == board[i][j+3] && board[i][j+2] != BoardPiece::None &&
                    board[i][j+3] != BoardPiece::None {
                        return true;
                    }
            }
        }
        return false;
    }


    fn check_win(&self) -> bool {
        let win = self.check_win_rows(self.board) || self.check_win_diags(self.board);

        let mut rotated_board: BoardType = make_blank_board();
        rotate(&self.board, &mut rotated_board);
        let win = win || self.check_win_rows(rotated_board) || self.check_win_diags(rotated_board);

        return win;
    }

    // IDK this feels too decoupled
    fn update_phase(&mut self) {
        if self.next_pos < 8 {
            self.phase = GamePhase::Drop;
        } else {
            if self.next_pos % 2 == 0 {
                self.phase = GamePhase::Move0;
            } else {
                self.phase = GamePhase::Move1;
            }
        }
    }

    pub fn new(ren: &'a mut Renderer<'a>) -> Self {
        return GameState {
            board: make_blank_board(),
            current_player: BoardPiece::Black,
            pieces_dropped: [0,0],
            renderer: ren,
            history: Vec::new(),
            next_pos: 0,
            phase: GamePhase::Drop,
        };
    }

    fn index_of_piece(&self, piece: BoardPiece) -> usize {
        match piece {
            BoardPiece::Red => {
                return 0;
            }
            _ => {
                return 1;
            }
        }
    }

    fn run_command(&mut self, command: Box<dyn CommandTrait>) {
        if command.is_valid(self) {
            command.perform(self);
            self.history.drain(self.next_pos..);
            self.history.push(command);
            self.next_pos +=1;
            //for cmd in self.history.iter() {
            //    cmd.print();
            //}
            //println!("");
        }
    }

    fn handle_click(&mut self, row: usize, col: usize) {
        match self.phase {
            GamePhase::Drop => self.run_command(Box::new(PieceDropCommand::new(self.current_player, row, col))),
            GamePhase::Move0 => self.run_command(Box::new(PieceMoveCommand0::new(self.current_player, row, col))),
            GamePhase::Move1 => self.run_command(Box::new(PieceMoveCommand1::new(self.current_player, row, col))),
        }
        self.update_phase();
    }

    pub fn redo_action(&mut self) {
        if self.next_pos+1 <= self.history.len() {
            let cmd = self.history[self.next_pos].clone();
            self.next_pos+=1;
            cmd.perform(self);
            self.update_phase();
        }
    }

    pub fn undo_action(&mut self) {
        if self.next_pos > 0 {
            self.next_pos-=1;
            let cmd = self.history[self.next_pos].clone();
            cmd.undo(self);
            self.update_phase();
        }
    }

}

impl<'a> SubscriberTrait for GameState<'a> {
    fn update(&mut self, message: Message) {
        match message {
            Message::DropPiece(x,y) => {
                if !self.check_win() {
                    let (row, col) = self.renderer.get_click_idx(x, y);
                    self.handle_click(row, col);
                }
            },
            Message::RedoMove => self.redo_action(),
            Message::UndoMove => self.undo_action(),
        }
        self.renderer.render(self.board, self.phase, self.current_player, self.check_win());
    }
}

pub trait CommandTrait {
    fn print(&self);
    fn perform(&self, state: &mut GameState);
    fn undo(&self, state: &mut GameState);
    fn is_valid(&self, state: &mut GameState) -> bool;
    fn box_clone(&self) -> Box<dyn CommandTrait>; // Gotta do some bullshit to make clone work :)
}

// Manually implement the standard Clone trait for Box<dyn MyTrait>
impl Clone for Box<dyn CommandTrait> {
    fn clone(&self) -> Self {
        self.box_clone()
    }
}

#[derive(Clone)]
pub struct PieceDropCommand {
    player: BoardPiece,
    row: usize,
    col: usize,
}

impl PieceDropCommand {
    pub fn new(player: BoardPiece, row: usize, col: usize) -> Self {
        return PieceDropCommand { player, row, col };
    }
}

impl CommandTrait for PieceDropCommand {
    fn print(&self) {
        println!("{:?}, {}, {}", self.player as u32, self.row, self.col)
    }

    fn perform(&self, state: &mut GameState) {
        state.board[self.col][self.row] = self.player;
        state.pieces_dropped[state.index_of_piece(self.player)] += 1;
        
        state.current_player = self.player.swap();
    }

    fn undo(&self, state: &mut GameState) {
        let pieces_dropped: &mut i32 = &mut (state.pieces_dropped[state.index_of_piece(self.player)]);

        if *pieces_dropped > 0 {
            state.current_player = self.player;
            *pieces_dropped -=1;
            state.board[self.col][self.row] = BoardPiece::None;
        }

    }

    fn is_valid(&self, state: &mut GameState) -> bool {
        if self.row > 4 || self.col > 4 {
            return false;
        }

        if state.pieces_dropped[state.index_of_piece(self.player)] >= 4 {
            return false;
        }

        if state.board[self.col][self.row] != BoardPiece::None {
            return false;
        }
        return true;
    }

    fn box_clone(&self) -> Box<dyn CommandTrait> {
        return Box::new(self.clone());
    }
    
}

#[derive(Clone)]
pub struct PieceMoveCommand0 {
    player: BoardPiece,
    row: usize,
    col: usize,
}

impl PieceMoveCommand0 {
    pub fn new(player: BoardPiece, row: usize, col: usize) -> Self {
        return PieceMoveCommand0 { player, row, col };
    }
}

impl CommandTrait for PieceMoveCommand0 {
    fn print(&self) {
        println!("{}, {}, {}", self.player as u32, self.row, self.col)
    }

    fn perform(&self, state: &mut GameState) {
        state.board[self.col][self.row] = BoardPiece::None;
    }

    fn undo(&self, state: &mut GameState) {
        state.board[self.col][self.row] = self.player;
    }

    fn is_valid(&self, state: &mut GameState) -> bool {
        if self.row > 4 || self.col > 4 {
            return false;
        }

        if state.board[self.col][self.row] != self.player {
            return false;
        }
        return true;
    }

    fn box_clone(&self) -> Box<dyn CommandTrait> {
        return Box::new(self.clone());
    }
    
}

#[derive(Clone)]
pub struct PieceMoveCommand1 {
    player: BoardPiece,
    row: usize,
    col: usize,
}

impl PieceMoveCommand1 {
    pub fn new(player: BoardPiece, row: usize, col: usize) -> Self {
        return PieceMoveCommand1 { player, row, col };
    }
}

impl CommandTrait for PieceMoveCommand1 {
    fn print(&self) {
        println!("{}, {}, {}", self.player as u32, self.row, self.col)
    }

    fn perform(&self, state: &mut GameState) {
        state.board[self.col][self.row] = self.player;
        state.current_player = self.player.swap();
    }

    fn undo(&self, state: &mut GameState) {
        state.board[self.col][self.row] = BoardPiece::None;
        state.current_player = self.player;

    }

    fn is_valid(&self, state: &mut GameState) -> bool {
        if self.row > 4 || self.col > 4 {
            return false;
        }

        if state.board[self.col][self.row] != BoardPiece::None {
            return false;
        }
        return true;
    }

    fn box_clone(&self) -> Box<dyn CommandTrait> {
        return Box::new(self.clone());
    }
    
}