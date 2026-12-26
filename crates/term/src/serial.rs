//! Serial lines, for the console port of a device without a network.

use crate::{Input, Output, Result, TermError, Terminal};
use serde::{Deserialize, Serialize};
use serialport::{DataBits, FlowControl, Parity, SerialPortType, StopBits};
use std::io::{ErrorKind, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::mpsc;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SerialPort {
    pub name: String,
    /// What the adapter calls itself.
    pub description: String,
}

pub fn ports() -> Vec<SerialPort> {
    let describe = |t: SerialPortType| match t {
        SerialPortType::UsbPort(u) => {
            [u.manufacturer, u.product].into_iter().flatten().collect::<Vec<_>>().join(" ")
        }
        SerialPortType::BluetoothPort => "Bluetooth".into(),
        SerialPortType::PciPort => "Built in".into(),
        SerialPortType::Unknown => String::new(),
    };
    let found = serialport::available_ports().unwrap_or_default();
    let mut out: Vec<SerialPort> = found
        .into_iter()
        .map(|p| SerialPort { description: describe(p.port_type), name: p.port_name })
        .collect();
    out.sort_by(|a, b| (a.name.len(), &a.name).cmp(&(b.name.len(), &b.name)));
    out
}

/// Opens a line with 8 data bits, no parity and one stop bit, as consoles use.
pub fn open(name: &str, speed: u32) -> Result<(Terminal, mpsc::Receiver<Output>)> {
    let port = serialport::new(name, speed)
        .data_bits(DataBits::Eight)
        .parity(Parity::None)
        .stop_bits(StopBits::One)
        .flow_control(FlowControl::None)
        .timeout(Duration::from_millis(50))
        .open();
    let failed = |e: serialport::Error| {
        let why = match e.kind() {
            serialport::ErrorKind::NoDevice => "There is no such port, or another program uses it".to_owned(),
            serialport::ErrorKind::Io(ErrorKind::PermissionDenied) => {
                "Another program uses this port".to_owned()
            }
            _ => e.to_string(),
        };
        TermError::Failed(format!("{name}: {why}"))
    };
    let mut reader = port.map_err(failed)?;
    let mut writer = reader.try_clone().map_err(failed)?;
    let (terminal, mut input) = Terminal::new();
    let (send, output) = mpsc::channel(256);
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    // Serial ports have no asynchronous interface that works everywhere.
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        let reason = loop {
            match reader.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    if send.blocking_send(Output::Data(buffer[..n].to_vec())).is_err() {
                        break String::new();
                    }
                }
                Ok(_) => {}
                Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
                Err(e) => break format!("The line was lost: {e}"),
            }
            if stopped.load(Ordering::Relaxed) {
                break String::new();
            }
        };
        let _ = send.blocking_send(Output::Closed(reason));
    });
    std::thread::spawn(move || {
        while let Some(i) = input.blocking_recv() {
            // A serial line has no size.
            if let Input::Keys(k) = i
                && writer.write_all(&k).and_then(|()| writer.flush()).is_err()
            {
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
    Ok((terminal, output))
}
