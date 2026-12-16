use std::{rc::Rc, sync::mpsc, thread};

pub enum LedState {
    High,
    Low,
    Blinking { duty_cycle: u16 },
}

/// Internal state of the LED indicators. DO NOT USE directly!
/// Please use `LedStatusHandler` and `LedStatusHandle` instead.
struct LedStatus {
    power: LedState,
    connection: LedState,
    error: LedState,

    power_led_function: fn(u16),
    connection_led_function: fn(u16),
    error_led_function: fn(u16),
}

impl LedStatus {
    fn new(
        power_led_function: fn(u16),
        connection_led_function: fn(u16),
        error_led_function: fn(u16),
    ) -> Self {
        Self {
            power: LedState::Low,
            connection: LedState::Low,
            error: LedState::Low,

            power_led_function,
            connection_led_function,
            error_led_function,
        }
    }

    fn set_power_on(&mut self) {
        (self.power_led_function)(u16::MAX);
        self.power = LedState::High;
    }

    fn set_power_off(&mut self) {
        (self.power_led_function)(u16::MIN);
        self.power = LedState::Low;
    }

    fn set_connection_pending(&mut self) {
        (self.connection_led_function)(u16::MAX / 2);
        self.connection = LedState::Blinking {
            duty_cycle: u16::MAX / 2,
        };
    }

    fn set_connection_sucessful(&mut self) {
        (self.connection_led_function)(u16::MAX);
        self.connection = LedState::High;
    }

    fn set_connection_offline(&mut self) {
        (self.connection_led_function)(u16::MIN);
        self.connection = LedState::Low;
    }

    fn set_error_high(&mut self) {
        (self.error_led_function)(u16::MAX);
        self.error = LedState::High;
    }

    fn set_error_low(&mut self) {
        (self.error_led_function)(u16::MAX);
        self.error = LedState::High;
    }

    fn set_error_long(&mut self) {
        (self.error_led_function)((u16::MAX as u32 * 3 / 4) as u16);
        self.error = LedState::High;
    }

    fn set_error_mid(&mut self) {
        (self.error_led_function)(u16::MAX / 2);
        self.error = LedState::High;
    }

    fn set_error_short(&mut self) {
        (self.error_led_function)(u16::MAX / 4);
        self.error = LedState::High;
    }
}

enum LedStatusMessages {
    Power(bool),
    Connection(ConnectionStatusMessages),
    Error(ErrorStatusMessages),
}

enum ConnectionStatusMessages {
    Connected,
    Connecting,
    Offline,
}

enum ErrorStatusMessages {
    Solid,
    Long,
    Mid,
    Short,
    None,
}

pub struct LedStatusHandler {
    led_status: LedStatus,
    receiver: mpsc::Receiver<LedStatusMessages>,
}

impl LedStatusHandler {
    fn new(led_status: LedStatus, receiver: mpsc::Receiver<LedStatusMessages>) -> Self {
        Self {
            led_status,
            receiver,
        }
    }

    /// Start the receiver in a separate thread. This will consume the handler.
    pub fn start_recv(mut self) {
        thread::spawn(move || {
            while let Ok(message) = self.receiver.try_recv() {
                match message {
                    LedStatusMessages::Power(power) => {
                        if power {
                            self.led_status.set_power_on();
                        } else {
                            self.led_status.set_power_off();
                        }
                    }
                    LedStatusMessages::Connection(connection_status_messages) => {
                        self.handle_connection_messages(connection_status_messages)
                    }
                    LedStatusMessages::Error(error_status_messages) => {
                        self.handle_error_messages(error_status_messages)
                    }
                }
            }
        });
    }

    fn handle_connection_messages(&mut self, connection_status_messages: ConnectionStatusMessages) {
        match connection_status_messages {
            ConnectionStatusMessages::Connected => self.led_status.set_connection_sucessful(),
            ConnectionStatusMessages::Connecting => self.led_status.set_connection_pending(),
            ConnectionStatusMessages::Offline => self.led_status.set_connection_offline(),
        }
    }

    fn handle_error_messages(&mut self, error_status_messages: ErrorStatusMessages) {
        match error_status_messages {
            ErrorStatusMessages::Solid => self.led_status.set_error_high(),
            ErrorStatusMessages::Mid => self.led_status.set_error_mid(),
            ErrorStatusMessages::Long => self.led_status.set_error_long(),
            ErrorStatusMessages::Short => self.led_status.set_error_short(),
            ErrorStatusMessages::None => self.led_status.set_error_low(),
        }
    }
}

/// Sends out messages to the handler.
/// Please use an reference counter to avoid cloning.
pub struct LedStatusHandle {
    sender: mpsc::Sender<LedStatusMessages>,
}

impl LedStatusHandle {
    fn new(sender: mpsc::Sender<LedStatusMessages>) -> Self {
        Self { sender }
    }

    pub fn set_power_on(&self) {
        self.sender
            .send(LedStatusMessages::Power(true))
            .expect("Error sending out led status message.")
    }

    pub fn set_power_off(&self) {
        self.sender
            .send(LedStatusMessages::Power(false))
            .expect("Error sending out led status message.")
    }

    pub fn set_connection_successful(&self) {
        self.sender
            .send(LedStatusMessages::Connection(
                ConnectionStatusMessages::Connected,
            ))
            .expect("Error sending out led status message.")
    }

    pub fn set_connection_connecting(&self) {
        self.sender
            .send(LedStatusMessages::Connection(
                ConnectionStatusMessages::Connecting,
            ))
            .expect("Error sending out led status message.")
    }

    pub fn set_connection_offline(&self) {
        self.sender
            .send(LedStatusMessages::Connection(
                ConnectionStatusMessages::Offline,
            ))
            .expect("Error sending out led status message.")
    }

    pub fn set_error_high(&self) {
        self.sender
            .send(LedStatusMessages::Error(ErrorStatusMessages::Solid))
            .expect("Error sending out led status message.");
    }

    pub fn set_error_long(&self) {
        self.sender
            .send(LedStatusMessages::Error(ErrorStatusMessages::Long))
            .expect("Error sending out led status message.");
    }

    pub fn set_error_mid(&self) {
        self.sender
            .send(LedStatusMessages::Error(ErrorStatusMessages::Mid))
            .expect("Error sending out led status message.");
    }

    pub fn set_error_short(&self) {
        self.sender
            .send(LedStatusMessages::Error(ErrorStatusMessages::Short))
            .expect("Error sending out led status message.");
    }

    pub fn set_error_low(&self) {
        self.sender
            .send(LedStatusMessages::Error(ErrorStatusMessages::None))
            .expect("Error sending out led status message.");
    }
}

pub fn generate_led_status_handle(
    power_led_function: fn(u16),
    connection_led_function: fn(u16),
    error_led_function: fn(u16),
) -> Rc<LedStatusHandle> {
    let (sender, receiver) = mpsc::channel();

    let led_status = LedStatus::new(
        power_led_function,
        connection_led_function,
        error_led_function,
    );

    let led_status_handler = LedStatusHandler::new(led_status, receiver);
    let led_status_handle = Rc::new(LedStatusHandle::new(sender));

    led_status_handler.start_recv();

    led_status_handle
}

#[cfg(test)]
mod tests {
    use crate::generate_led_status_handle;

    #[test]
    fn test_initialization() {
        let handle = generate_led_status_handle(|_| {}, |_| {}, |_| {});

        handle.set_power_on();
    }

    #[test]
    fn test_normal_operation() {
        let handle = generate_led_status_handle(
            |i| {
                assert_eq!(u16::MAX, i);
            },
            |i| {
                assert_eq!(u16::MAX / 2, i);
            },
            |i| {
                assert_eq!(u16::MIN, i);
            },
        );

        handle.set_power_on();
        handle.set_connection_connecting();
        handle.set_error_low();
    }
}
