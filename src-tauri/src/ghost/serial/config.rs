//! Serial Connection Configuration
//!
//! Configuration structures for serial port connections.

use serde::{Deserialize, Serialize};

/// Serial port parity setting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SerialParity {
    #[default]
    None,
    Odd,
    Even,
}

impl From<SerialParity> for serialport::Parity {
    fn from(p: SerialParity) -> Self {
        match p {
            SerialParity::None => serialport::Parity::None,
            SerialParity::Odd => serialport::Parity::Odd,
            SerialParity::Even => serialport::Parity::Even,
        }
    }
}

impl From<serialport::Parity> for SerialParity {
    fn from(p: serialport::Parity) -> Self {
        match p {
            serialport::Parity::None => SerialParity::None,
            serialport::Parity::Odd => SerialParity::Odd,
            serialport::Parity::Even => SerialParity::Even,
        }
    }
}

/// Serial port flow control setting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SerialFlowControl {
    #[default]
    None,
    Hardware,
    Software,
}

impl From<SerialFlowControl> for serialport::FlowControl {
    fn from(fc: SerialFlowControl) -> Self {
        match fc {
            SerialFlowControl::None => serialport::FlowControl::None,
            SerialFlowControl::Hardware => serialport::FlowControl::Hardware,
            SerialFlowControl::Software => serialport::FlowControl::Software,
        }
    }
}

impl From<serialport::FlowControl> for SerialFlowControl {
    fn from(fc: serialport::FlowControl) -> Self {
        match fc {
            serialport::FlowControl::None => SerialFlowControl::None,
            serialport::FlowControl::Hardware => SerialFlowControl::Hardware,
            serialport::FlowControl::Software => SerialFlowControl::Software,
        }
    }
}

/// Serial port stop bits setting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SerialStopBits {
    #[default]
    One,
    Two,
}

impl From<SerialStopBits> for serialport::StopBits {
    fn from(sb: SerialStopBits) -> Self {
        match sb {
            SerialStopBits::One => serialport::StopBits::One,
            SerialStopBits::Two => serialport::StopBits::Two,
        }
    }
}

impl From<serialport::StopBits> for SerialStopBits {
    fn from(sb: serialport::StopBits) -> Self {
        match sb {
            serialport::StopBits::One => SerialStopBits::One,
            serialport::StopBits::Two => SerialStopBits::Two,
        }
    }
}

/// Serial port data bits setting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SerialDataBits {
    Five,
    Six,
    Seven,
    #[default]
    Eight,
}

impl From<SerialDataBits> for serialport::DataBits {
    fn from(db: SerialDataBits) -> Self {
        match db {
            SerialDataBits::Five => serialport::DataBits::Five,
            SerialDataBits::Six => serialport::DataBits::Six,
            SerialDataBits::Seven => serialport::DataBits::Seven,
            SerialDataBits::Eight => serialport::DataBits::Eight,
        }
    }
}

impl From<serialport::DataBits> for SerialDataBits {
    fn from(db: serialport::DataBits) -> Self {
        match db {
            serialport::DataBits::Five => SerialDataBits::Five,
            serialport::DataBits::Six => SerialDataBits::Six,
            serialport::DataBits::Seven => SerialDataBits::Seven,
            serialport::DataBits::Eight => SerialDataBits::Eight,
        }
    }
}

/// Common baud rates for quick selection
pub const COMMON_BAUD_RATES: &[u32] = &[
    300, 1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600,
];

/// Serial connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerialConnectionConfig {
    /// Serial port name (e.g., "COM1" on Windows, "/dev/ttyUSB0" on Linux)
    pub port: String,
    /// Baud rate (e.g., 9600, 115200)
    pub baud_rate: u32,
    /// Data bits (5-8)
    pub data_bits: SerialDataBits,
    /// Stop bits (1-2)
    pub stop_bits: SerialStopBits,
    /// Parity setting
    pub parity: SerialParity,
    /// Flow control setting
    pub flow_control: SerialFlowControl,
    /// Read timeout in milliseconds (0 = non-blocking)
    pub timeout_ms: u64,
    /// Whether to enable DTR (Data Terminal Ready) on open
    pub dtr_on_open: bool,
    /// Whether to enable RTS (Request To Send) on open
    pub rts_on_open: bool,
    /// Line ending to use when sending data
    pub line_ending: LineEnding,
    /// Connection name for display
    pub name: String,
}

/// Line ending options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LineEnding {
    /// No line ending conversion
    #[default]
    None,
    /// Carriage Return (\r)
    Cr,
    /// Line Feed (\n)
    Lf,
    /// Carriage Return + Line Feed (\r\n)
    CrLf,
}

impl LineEnding {
    /// Get the line ending bytes
    pub fn as_bytes(&self) -> &'static [u8] {
        match self {
            LineEnding::None => b"",
            LineEnding::Cr => b"\r",
            LineEnding::Lf => b"\n",
            LineEnding::CrLf => b"\r\n",
        }
    }
}

impl Default for SerialConnectionConfig {
    fn default() -> Self {
        Self {
            port: String::new(),
            baud_rate: 9600,
            data_bits: SerialDataBits::Eight,
            stop_bits: SerialStopBits::One,
            parity: SerialParity::None,
            flow_control: SerialFlowControl::None,
            timeout_ms: 1000,
            dtr_on_open: true,
            rts_on_open: true,
            line_ending: LineEnding::CrLf,
            name: String::new(),
        }
    }
}

/// Information about an available serial port
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerialPortInfo {
    /// Port name (e.g., "COM1", "/dev/ttyUSB0")
    pub port_name: String,
    /// Port type description
    pub port_type: String,
    /// USB vendor ID (if USB device)
    pub vid: Option<u16>,
    /// USB product ID (if USB device)
    pub pid: Option<u16>,
    /// Serial number (if available)
    pub serial_number: Option<String>,
    /// Manufacturer name (if available)
    pub manufacturer: Option<String>,
    /// Product name (if available)
    pub product: Option<String>,
}

impl From<serialport::SerialPortInfo> for SerialPortInfo {
    fn from(info: serialport::SerialPortInfo) -> Self {
        let (port_type, vid, pid, serial_number, manufacturer, product) = match info.port_type {
            serialport::SerialPortType::UsbPort(usb) => (
                "USB".to_string(),
                Some(usb.vid),
                Some(usb.pid),
                usb.serial_number,
                usb.manufacturer,
                usb.product,
            ),
            serialport::SerialPortType::PciPort => {
                ("PCI".to_string(), None, None, None, None, None)
            }
            serialport::SerialPortType::BluetoothPort => {
                ("Bluetooth".to_string(), None, None, None, None, None)
            }
            serialport::SerialPortType::Unknown => {
                ("Unknown".to_string(), None, None, None, None, None)
            }
        };

        Self {
            port_name: info.port_name,
            port_type,
            vid,
            pid,
            serial_number,
            manufacturer,
            product,
        }
    }
}
