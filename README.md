# lau-port

One way for an agent to send and receive messages, whatever is at the other end. Your
code talks to a `Port`; what carries the message can change without touching it.

**Included:** a port in memory (for tests and for joining parts of one program), a port
that writes to standard output, and a port that appends to a file. The last two only
send. **Not included:** Telegram, Slack, MQTT, serial and the rest of `PortProtocol`.
Those are names for ports you write yourself, shown below.

## Quick start

```toml
[dependencies]
lau-port = "0.2"
```

```rust
use lau_port::{InboundMessage, MemoryPort, OutboundMessage, Port, PortDirection, PortProtocol};

let mut port = MemoryPort::new("chat", PortProtocol::Telegram, PortDirection::Bidirectional);
port.connect().unwrap(); // a port refuses to work until it is connected

// Pretend someone wrote to us.
port.inject(InboundMessage::text("what is the depth?"));

// The agent: answer each message. It would look the same with a real chat service.
for message in port.receive().unwrap() {
    if message.as_text() == Some("what is the depth?") {
        port.send(OutboundMessage::reply(&message.id, "4.2 m")).unwrap();
    }
}

// See what was sent.
let sent = port.drain_outbox();
assert_eq!(sent[0].content.as_text(), Some("4.2 m"));
```

## Several ports at once

```rust
use lau_port::{MemoryPort, OutboundMessage, PortDirection, PortProtocol, PortRegistry, StdioPort};

let mut ports = PortRegistry::new();
ports.register(Box::new(StdioPort::new("screen")));
ports.register(Box::new(MemoryPort::new(
    "alerts",
    PortProtocol::Custom("alerts".into()),
    PortDirection::Outbound,
)));
for (id, result) in ports.connect_all() {
    result.unwrap_or_else(|e| panic!("{id}: {e}"));
}
ports.send("screen", OutboundMessage::text("hello")).unwrap(); // prints hello
assert!(ports.send("nowhere", OutboundMessage::text("?")).is_err());
```

## Write your own port

Implement `Port`: nine short methods. `cargo run --example custom_port` is a complete one
you can copy; it writes each message in capitals to standard error.

## API

| Call | Result |
|---|---|
| `MemoryPort::new(id, protocol, direction)` | `.inject(message)` puts one in; `.drain_outbox()` takes out what was sent |
| `StdioPort::new(id)` | sending prints a line; receiving is an error |
| `FilePort::new(id, path, format)` | sending appends. `FileFormat::Jsonl` keeps the whole message, `Csv` the id, target and text, `Raw` the text only |
| `InboundMessage::text(s)`, `OutboundMessage::text(s)`, `OutboundMessage::reply(id, s)` | a message with a new id |
| `Port`: `.connect()`, `.send(message)`, `.receive()`, `.disconnect()` | `Result<_, PortError>` |
| `Port`: `.is_connected()`, `.stats()` | `bool`; a `PortStats` with `messages_sent`, `messages_received`, `bytes_sent`, `bytes_received`, `last_activity`, and `errors` and `avg_latency_ms`, which the included ports leave at 0 |
| `PortRegistry`: `.register(port)`, `.connect_all()`, `.send(id, message)`, `.receive_all()` | the same, for many ports |
| `PortConfig::from_json(s)`, `.to_json()` | settings for a port as JSON |

Bring `Port` into scope (`use lau_port::Port;`) to call its methods.
`max_rate` and `deadband` in `PortConfig` are stored for your own use. Nothing enforces them.

## Where it fits

Part of the [SuperInstance](https://github.com/SuperInstance) agent crates. It works on its own.

- [lau-affordance](https://github.com/SuperInstance/lau-affordance) decides whether an action is allowed before you send it.
- [lau-intention](https://github.com/SuperInstance/lau-intention) turns a goal into steps for agents to carry out.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
