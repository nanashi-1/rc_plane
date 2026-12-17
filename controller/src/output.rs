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
    pub fn to_packet(self) -> [u8; 19] {
        let mut pkt = [0u8; 19];
        pkt[0] = 0xA7;
        pkt[1] = 0x5C;

        pkt[2..6].copy_from_slice(&self.thrust.to_le_bytes());
        pkt[6..10].copy_from_slice(&self.yaw.to_le_bytes());
        pkt[10..14].copy_from_slice(&self.roll.to_le_bytes());
        pkt[14..18].copy_from_slice(&self.pitch.to_le_bytes());

        pkt[18] = pkt[2..18].iter().fold(0u8, |acc, &b| acc ^ b);
        pkt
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
