use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.expect("read request line");
        let result = match telysta_application::audio::render_speech(&line) {
            Ok(response) => serde_json::to_value(response).expect("report"),
            Err(error) => serde_json::json!({"error":error}),
        };
        println!("{}", serde_json::to_string(&result).expect("JSON response"));
    }
}
