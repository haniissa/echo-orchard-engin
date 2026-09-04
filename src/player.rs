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
    pub frame_timer: f32,     //elapsed time in seconds
    pub frame_durection: f32, // duration per frame in seconds
}

//x, y -> Player(Self)
impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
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
    pub fn update_intent(&mut self, delta_time: f32, keyboard_state: &KeyboardState) -> [f32; 2] {
        let mut move_dx = 0.0_f32;
        let mut move_dy = 0.0_f32;
        let mut is_moving = false;

        //1. Read Inputs
        if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::W) {
            move_dy -= 1.0;
            self.direction = Direction::Up;
            is_moving = true;
        }
        if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::S) {
            move_dy += 1.0;
            self.direction = Direction::Down;
            is_moving = true;
        }
        if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::A) {
            move_dx -= 1.0;
            self.direction = Direction::Side;
            self.flip_x = true; // Mirror texture horizontally for left
            is_moving = true;
        }
        if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::D) {
            move_dx += 1.0;
            self.direction = Direction::Side;
            self.flip_x = false;
            is_moving = true;
        }
        let current_move_step = self.speed * delta_time;

        //2. Normalize diagonal velocity
        if move_dx != 0.0 || move_dy != 0.0 {
            //Diagonal movement: divide by sqrt(2) = 0.7071 to keep constant speed
            // let len = (move_dx * move_dx + move_dy * move_dy).sqrt();
            // move_dx = (move_dx / len) * current_move_step;
            // move_dy = (move_dy / len) * current_move_step;
            let inv_sqrt2 = 0.70710678_f32;
            move_dx *= inv_sqrt2 * current_move_step;
            move_dy *= inv_sqrt2 * current_move_step;
        } else if move_dx != 0.0 {
            move_dx *= current_move_step;
        } else if move_dy != 0.0 {
            move_dy *= current_move_step;
        }

        //3. Final NaN safety check
        if move_dx.is_nan() {
            move_dx = 0.0;
        }
        if move_dy.is_nan() {
            move_dy = 0.0;
        }

        //3. Update State & Tick Animation Timer
        if is_moving {
            self.state = PlayerState::Walk;
            self.frame_timer += delta_time;

            //Tick frame forward
            if self.frame_timer >= self.frame_durection {
                self.current_frame = (self.current_frame + 1) % self.max_frames;
                self.frame_timer = 0.0;
            }
        } else {
            //Standing still resets animation
            self.state = PlayerState::Idle;
            self.current_frame = 0;
            self.frame_timer = 0.0;
        }
        [move_dx, move_dy]
    }

    ///Helper to get the correct row on the spritesheet based on dirction
    pub fn get_sprite_row(&self) -> u32 {
        match self.direction {
            Direction::Down => 0,
            Direction::Side => 1,
            Direction::Up => 2,
        }
    }
}
