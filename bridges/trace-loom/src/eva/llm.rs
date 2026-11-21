use std::process::{Command, Stdio};

pub fn escape_json(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            _ => escaped.push(character),
        }
    }
    escaped
}

pub fn response_from_json(text: &str) -> Option<String> {
    let marker = "\"response\":\"";
    let start = text.find(marker)? + marker.len();
    let characters: Vec<char> = text[start..].chars().collect();
    let mut response = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '"' {
            break;
        }
        if character == '\\' {
            index += 1;
            let escaped = *characters.get(index)?;
            match escaped {
                'n' => response.push('\n'),
                't' => response.push('\t'),
                'r' => response.push('\r'),
                '"' => response.push('"'),
                '\\' => response.push('\\'),
                '/' => response.push('/'),
                'u' => {
                    if index + 4 < characters.len() {
                        let hex: String = characters[index + 1..index + 5].iter().collect();
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(decoded) = char::from_u32(code) {
                                response.push(decoded);
                            }
                        }
                        index += 4;
                    }
                }
                other => response.push(other),
            }
        } else {
            response.push(character);
        }
        index += 1;
    }
    let response = response.trim().to_string();
    (!response.is_empty()).then_some(response)
}

pub fn generate(model: &str, prompt: &str, max_predict: u32) -> Option<String> {
    let body = format!(
        "{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false,\"options\":{{\"temperature\":0.2,\"num_predict\":{}}}}}",
        escape_json(model),
        escape_json(prompt),
        max_predict
    );
    let mut child = Command::new("curl")
        .args([
            "-s",
            "--max-time",
            "120",
            "-X",
            "POST",
            "http://localhost:11434/api/generate",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    {
        let mut stdin = child.stdin.take()?;
        use std::io::Write;
        stdin.write_all(body.as_bytes()).ok()?;
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    response_from_json(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_json_handles_quotes_and_newlines() {
        assert_eq!(escape_json("a\"b\nc"), "a\\\"b\\nc");
    }

    #[test]
    fn response_from_json_decodes_escapes() {
        let text = "{\"response\":\"hello\\nworld\"}";
        assert_eq!(response_from_json(text), Some(String::from("hello\nworld")));
    }
}
