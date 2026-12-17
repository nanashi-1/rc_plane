use crate::gamepad::GamepadInput;

const ROLL_STEER_DEAD_ZONE: f32 = 0.2;

// keep this under 32-bytes
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Output {
    pub thrust: f32,
    pub yaw: f32,
    pub roll: f32,
    pub pitch: f32,
}

impl Output {
    pub fn as_bytes(&self) -> &[u8] {
        let ptr = (self as *const Self).cast::<u8>();
        unsafe { std::slice::from_raw_parts(ptr, std::mem::size_of::<Self>()) }
    }
}

pub fn generate_output(input: &GamepadInput) -> Output {
    let roll = if input.left_x.abs() < ROLL_STEER_DEAD_ZONE {
        input.right_x
    } else {
        0.
    };

    Output {
        thrust: input.right_trigger,
        yaw: input.left_x,
        roll,
        pitch: input.left_y,
    }
}
