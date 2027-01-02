//! A complete port to copy: it writes each message, in capitals, to standard error.
use lau_port::{InboundMessage, OutboundMessage, Port, PortDirection, PortError};
use lau_port::{PortProtocol, PortStats};
use std::sync::Mutex;

struct ShoutPort {
    id: String,
    connected: bool,
    // `send` takes `&self`, so anything it changes sits behind a lock.
    stats: Mutex<PortStats>,
}

impl Port for ShoutPort {
    fn id(&self) -> &str {
        &self.id
    }
    fn protocol(&self) -> PortProtocol {
        PortProtocol::Custom("shout".into())
    }
    fn direction(&self) -> PortDirection {
        PortDirection::Outbound
    }
    fn connect(&mut self) -> Result<(), PortError> {
        self.connected = true; // open your socket or serial line here
        Ok(())
    }
    fn disconnect(&mut self) -> Result<(), PortError> {
        self.connected = false;
        Ok(())
    }
    fn is_connected(&self) -> bool {
        self.connected
    }
    fn send(&self, message: OutboundMessage) -> Result<(), PortError> {
        if !self.connected {
            return Err(PortError::NotConnected(self.id.clone()));
        }
        let text = message
            .content
            .as_text()
            .ok_or_else(|| PortError::SendFailed("only text can be shouted".into()))?;
        eprintln!("{}", text.to_uppercase());
        if let Ok(mut stats) = self.stats.lock() {
            stats.messages_sent += 1;
            stats.bytes_sent += text.len() as u64;
        }
        Ok(())
    }
    fn receive(&self) -> Result<Vec<InboundMessage>, PortError> {
        Err(PortError::ReceiveFailed("this port only sends".into()))
    }
    fn stats(&self) -> PortStats {
        self.stats.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

fn main() -> Result<(), PortError> {
    let mut port = ShoutPort {
        id: "shout".into(),
        connected: false,
        stats: Mutex::default(),
    };
    port.connect()?;
    port.send(OutboundMessage::text("land ahead"))?;
    println!("sent {} message", port.stats().messages_sent);
    Ok(())
}
