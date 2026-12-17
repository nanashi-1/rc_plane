use std::fmt::{self, Display};

use gilrs::{Axis, Button, EventType, GamepadId, Gilrs, PowerInfo};

/// Logical state of a digital gamepad button.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    #[default]
    Up,
    Down,
}

impl Display for ButtonState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Up => f.write_str("Up"),
            Self::Down => f.write_str("Down"),
        }
    }
}

/// Snapshot of the latest gamepad button, trigger, and stick inputs.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct GamepadInput {
    pub north: ButtonState,
    pub east: ButtonState,
    pub west: ButtonState,
    pub south: ButtonState,

    pub left: ButtonState,
    pub right: ButtonState,
    pub up: ButtonState,
    pub down: ButtonState,

    pub left_trigger: f32,
    pub right_trigger: f32,

    pub left_x: f32,
    pub left_y: f32,

    pub right_x: f32,
    pub right_y: f32,
}

impl GamepadInput {
    /// Updates input state from a single `gilrs` event.
    pub fn apply_event(&mut self, event: &EventType) {
        match *event {
            EventType::ButtonPressed(button, _) => self.set_button(button, ButtonState::Down),
            EventType::ButtonReleased(button, _) => self.set_button(button, ButtonState::Up),
            EventType::ButtonChanged(Button::LeftTrigger2, value, _) => {
                self.left_trigger = value;
            }
            EventType::ButtonChanged(Button::RightTrigger2, value, _) => {
                self.right_trigger = value;
            }
            EventType::AxisChanged(Axis::LeftStickX, value, _) => self.left_x = value,
            EventType::AxisChanged(Axis::LeftStickY, value, _) => self.left_y = value,
            EventType::AxisChanged(Axis::RightStickX, value, _) => self.right_x = value,
            EventType::AxisChanged(Axis::RightStickY, value, _) => self.right_y = value,
            _ => {}
        }
    }

    fn set_button(&mut self, button: Button, state: ButtonState) {
        let target = match button {
            Button::North => &mut self.north,
            Button::East => &mut self.east,
            Button::West => &mut self.west,
            Button::South => &mut self.south,
            Button::DPadLeft => &mut self.left,
            Button::DPadRight => &mut self.right,
            Button::DPadUp => &mut self.up,
            Button::DPadDown => &mut self.down,
            _ => return,
        };
        *target = state;
    }
}

/// Summary metadata for a connected gamepad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamepadInfo {
    pub name: String,
    pub id: GamepadId,
    pub power_info: PowerInfo,
}

impl GamepadInfo {
    /// Collects metadata for all currently connected gamepads.
    pub fn list_connected(gilrs: &Gilrs) -> Vec<Self> {
        gilrs
            .gamepads()
            .map(|(id, pad)| Self {
                name: pad.name().to_string(),
                id,
                power_info: pad.power_info(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_state_display_matches_variant() {
        assert_eq!(ButtonState::Up.to_string(), "Up");
        assert_eq!(ButtonState::Down.to_string(), "Down");
    }

    #[test]
    fn set_button_updates_only_targeted_button() {
        let mut input = GamepadInput::default();
        input.set_button(Button::North, ButtonState::Down);
        input.set_button(Button::DPadLeft, ButtonState::Down);

        assert_eq!(input.north, ButtonState::Down);
        assert_eq!(input.east, ButtonState::Up);
        assert_eq!(input.left, ButtonState::Down);
        assert_eq!(input.right, ButtonState::Up);

        input.set_button(Button::North, ButtonState::Up);
        assert_eq!(input.north, ButtonState::Up);
    }
}
