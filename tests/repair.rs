use lau_port::*;

fn tmp(name: &str) -> String {
    let p = std::env::temp_dir().join(format!("lau-port-{name}-{}", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p.to_str().unwrap().to_string()
}

/// A plain RFC 4180 reader, written independently of the writer.
fn parse_csv(s: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let (mut row, mut cell, mut quoted) = (Vec::new(), String::new(), false);
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if quoted && it.peek() == Some(&'"') => cell.push(it.next().unwrap()),
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    rows
}

#[test]
fn csv_records_read_back_whole() {
    let path = tmp("csv");
    let mut port = FilePort::new("f", &path, FileFormat::Csv);
    port.connect().unwrap();
    let alphabet = ['a', ',', '"', '\n', '\r', ' ', 'é'];
    let mut seed = 11u64;
    let mut sent = Vec::new();
    for _ in 0..200 {
        let mut text = String::new();
        for _ in 0..(seed % 120) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            text.push(alphabet[(seed >> 33) as usize % alphabet.len()]);
        }
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let msg = OutboundMessage::text(&text);
        sent.push(vec![msg.id.clone(), String::new(), text]);
        port.send(msg).unwrap();
    }
    let written = std::fs::read_to_string(&path).unwrap();
    assert_eq!(parse_csv(&written), sent);
}

#[test]
fn csv_refuses_content_it_cannot_hold() {
    let path = tmp("bin");
    let mut port = FilePort::new("f", &path, FileFormat::Csv);
    port.connect().unwrap();
    let mut msg = OutboundMessage::text("");
    msg.content = MessageContent::File {
        data: vec![1, 2, 3],
        mime: "x/y".into(),
        name: "n".into(),
    };
    assert!(port.send(msg).is_err());
}
