//! Persistent local stdin/stdout RPC adapter: one JSON request and response per
//! line. No network listener and no browser-generated language or project state.
use std::io::{self, BufRead, Read, Write};
use telysta_application::finite::{finite_project, FiniteApplicationError, MAX_REQUEST_BYTES};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    loop {
        let mut bytes = Vec::new();
        let read = input
            .by_ref()
            .take((MAX_REQUEST_BYTES + 2) as u64)
            .read_until(b'\n', &mut bytes)?;
        if read == 0 {
            break;
        }
        let too_long = bytes.len() > MAX_REQUEST_BYTES + usize::from(bytes.last() == Some(&b'\n'));
        if too_long && bytes.last() != Some(&b'\n') {
            // Drain an oversized line with bounded memory before accepting the
            // next request, so its tail cannot become an unintended operation.
            loop {
                let buffer = input.fill_buf()?;
                if buffer.is_empty() {
                    break;
                }
                let end = buffer.iter().position(|b| *b == b'\n');
                let consumed = end.map_or(buffer.len(), |index| index + 1);
                input.consume(consumed);
                if end.is_some() {
                    break;
                }
            }
        }
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        let result = if too_long {
            Err(FiniteApplicationError {
                code: "input_too_long",
                message: "finite project request exceeds 128 KiB".into(),
            })
        } else {
            match std::str::from_utf8(&bytes) {
                Ok(raw) => finite_project(raw),
                Err(error) => Err(FiniteApplicationError {
                    code: "invalid_request",
                    message: error.to_string(),
                }),
            }
        };
        match result {
            Ok(response) => serde_json::to_writer(&mut output, &response)?,
            Err(error) => serde_json::to_writer(&mut output, &serde_json::json!({"error":error}))?,
        }
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}
