use std::time::Duration;

use serialport::{SerialPort, SerialPortType};

/// A device that will send the flight command to the RC plane.
/// Usually a microcontroller.
#[derive(Clone)]
pub struct Sender {
    pub name: String,
    pub type_: SerialPortType,
}

impl Sender {
    /// List all the available serial ports.
    /// Not everything in this list are actual senders.
    pub fn list_senders() -> color_eyre::Result<Vec<Self>> {
        let mut senders = vec![];
        for p in serialport::available_ports()? {
            senders.push(Self {
                name: p.port_name,
                type_: p.port_type,
            });
        }

        Ok(senders)
    }

    /// Open the port.
    pub fn open(&self) -> color_eyre::Result<OpenSender> {
        let port = serialport::new(&self.name, 115_200)
            .timeout(Duration::from_millis(10))
            .open()?;

        Ok(OpenSender { port })
    }
}

impl Default for Sender {
    fn default() -> Self {
        Self {
            name: Default::default(),
            type_: SerialPortType::Unknown,
        }
    }
}

/// Opened port.
pub struct OpenSender {
    port: Box<dyn SerialPort>,
}

impl OpenSender {
    /// Write a message to the open port.
    pub fn write(&mut self, buf: &[u8; 19]) -> color_eyre::Result<()> {
        self.port.write_all(buf)?;

        Ok(())
    }
}
