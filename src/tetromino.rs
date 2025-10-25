use rand::Rng;
use rand::rngs::OsRng;

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TetrominoType {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl TetrominoType {
    pub fn color(&self) -> &str {
        match self {
            TetrominoType::I => "#00f0f0", // Cyan
            TetrominoType::O => "#f0f000", // Yellow
            TetrominoType::T => "#a000f0", // Purple
            TetrominoType::S => "#00f000", // Green
            TetrominoType::Z => "#f00000", // Red
            TetrominoType::J => "#0000f0", // Blue
            TetrominoType::L => "#f0a000", // Orange
        }
    }

    fn get_shape(&self, rotation: usize) -> Vec<Vec<bool>> {
        match self {
            TetrominoType::I => match rotation % 4 {
                0 => vec![
                    vec![false, false, false, false],
                    vec![true, true, true, true],
                    vec![false, false, false, false],
                    vec![false, false, false, false],
                ],
                1 => vec![
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                ],
                2 => vec![
                    vec![false, false, false, false],
                    vec![false, false, false, false],
                    vec![true, true, true, true],
                    vec![false, false, false, false],
                ],
                _ => vec![
                    vec![false, true, false, false],
                    vec![false, true, false, false],
                    vec![false, true, false, false],
                    vec![false, true, false, false],
                ],
            },
            TetrominoType::O => vec![
                vec![false, true, true, false],
                vec![false, true, true, false],
                vec![false, false, false, false],
            ],
            TetrominoType::T => match rotation % 4 {
                0 => vec![
                    vec![false, true, false],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                1 => vec![
                    vec![false, true, false],
                    vec![false, true, true],
                    vec![false, true, false],
                ],
                2 => vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![false, true, false],
                ],
                _ => vec![
                    vec![false, true, false],
                    vec![true, true, false],
                    vec![false, true, false],
                ],
            },
            TetrominoType::S => match rotation % 4 {
                0 | 2 => vec![
                    vec![false, true, true],
                    vec![true, true, false],
                    vec![false, false, false],
                ],
                _ => vec![
                    vec![false, true, false],
                    vec![false, true, true],
                    vec![false, false, true],
                ],
            },
            TetrominoType::Z => match rotation % 4 {
                0 | 2 => vec![
                    vec![true, true, false],
                    vec![false, true, true],
                    vec![false, false, false],
                ],
                _ => vec![
                    vec![false, false, true],
                    vec![false, true, true],
                    vec![false, true, false],
                ],
            },
            TetrominoType::J => match rotation % 4 {
                0 => vec![
                    vec![true, false, false],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                1 => vec![
                    vec![false, true, true],
                    vec![false, true, false],
                    vec![false, true, false],
                ],
                2 => vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![false, false, true],
                ],
                _ => vec![
                    vec![false, true, false],
                    vec![false, true, false],
                    vec![true, true, false],
                ],
            },
            TetrominoType::L => match rotation % 4 {
                0 => vec![
                    vec![false, false, true],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                1 => vec![
                    vec![false, true, false],
                    vec![false, true, false],
                    vec![false, true, true],
                ],
                2 => vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![true, false, false],
                ],
                _ => vec![
                    vec![true, true, false],
                    vec![false, true, false],
                    vec![false, true, false],
                ],
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tetromino {
    pub piece_type: TetrominoType,
    pub x: i32,
    pub y: i32,
    pub rotation: usize,
}

impl Tetromino {
    pub fn new(piece_type: TetrominoType) -> Self {
        Tetromino {
            piece_type,
            x: (BOARD_WIDTH as i32 / 2) - 2,
            y: -1,
            rotation: 0,
        }
    }

    pub fn random() -> Self {
        let types = [
            TetrominoType::I,
            TetrominoType::O,
            TetrominoType::T,
            TetrominoType::S,
            TetrominoType::Z,
            TetrominoType::J,
            TetrominoType::L,
        ];
        
        let mut rng = OsRng;
        let random_type = types[rng.gen_range(0..types.len())];
        Self::new(random_type)
    }

    pub fn shape(&self) -> Vec<Vec<bool>> {
        self.piece_type.get_shape(self.rotation)
    }

    pub fn rotate(&mut self, clockwise: bool) {
        if clockwise {
            self.rotation = (self.rotation + 1) % 4;
        } else {
            self.rotation = if self.rotation == 0 { 3 } else { self.rotation - 1 };
        }
    }
}
