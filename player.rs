
use sdl3::keyboard::KeyboardState;

//represent the possible Player state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlayerState {
    Idle,
    Walk,
}

//represent the player direction
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Side, // Shared for Left/Right
}

pub struct Player {
    pub position: [f32; 2],
    pub state: PlayerState,
    pub direction: Direction,
    pub flip_x: bool,
    pub speed: f32,
    pub hitbox_size: f32,

    //Animation state
    pub current_frame: u32,
    pub max_frames: u32,
    pub frame_timer: f32, //elapsed time in seconds
    pub frame_durection:f32, // duration per frame in seconds
}

//x, y -> Player(Self)
impl Player {
    pub fn new(x:f32, y:f32) -> Self{
        Self{
            position: [x, y],
            state: PlayerState::Idle,
            direction: Direction::Down,
            flip_x: false,
            speed: 200.0,
            hitbox_size: 48.0,

            current_frame: 0,
            max_frames: 6, //Total width (384) / Title width (64) = 6 columns
            frame_timer: 0.0,
            frame_durection: 0.150, //150ms per frame
        }
    }
    ///Process input and return the desrired movement vector [dx, dy]
    /// also updates facing direction and animation timers.
    pub fn update_intent(&mut self, delta_time: f32, keyboard_state: &KeyboardState) ->[f32; 2]{
        let mut move_dx = 0.0_f32;
        let mut move_dy = 0.0_f32;

    }
}
