//! Limpieza de líneas de CI y enmascarado de tokens variables.

/// Quita secuencias ANSI (CSI y OSC), el timestamp ISO de GitHub Actions y los marcadores `##[...]`
/// (`##[error]`/`##[warning]` se reescriben como `error:`/`warning:` para no perder el nivel).
pub fn normalize(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let cs: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\u{1b}' {
            match cs.get(i + 1) {
                Some('[') => {
                    i += 2;
                    while i < cs.len() && !('@'..='~').contains(&cs[i]) {
                        i += 1;
                    }
                    i += 1;
                    continue;
                }
                Some(']') => {
                    i += 2;
                    while i < cs.len()
                        && cs[i] != '\u{7}'
                        && !(cs[i] == '\u{1b}' && cs.get(i + 1) == Some(&'\\'))
                    {
                        i += 1;
                    }
                    i += if cs.get(i) == Some(&'\u{7}') { 1 } else { 2 };
                    continue;
                }
                _ => {
                    i += 1;
                    continue;
                }
            }
        }
        if cs[i] == '\r' {
            // Barras de progreso: sólo cuenta lo que queda tras el último retorno de carro.
            out.clear();
            i += 1;
            continue;
        }
        out.push(cs[i]);
        i += 1;
    }
    let mut s = out.trim_end().to_string();
    if let Some(rest) = strip_gha_timestamp(&s) {
        s = rest.to_string();
    }
    if let Some(rest) = s.strip_prefix("##[") {
        if let Some((cmd, after)) = rest.split_once(']') {
            // Las anotaciones de GitHub conservan su nivel: `##[error]x` → `error: x`.
            s = match cmd {
                "error" | "warning" => format!("{cmd}: {after}"),
                _ => after.to_string(),
            };
        }
    }
    s
}

/// `2024-05-01T12:00:00.1234567Z texto` → `texto`.
fn strip_gha_timestamp(s: &str) -> Option<&str> {
    let (ts, rest) = s.split_once(' ')?;
    let b = ts.as_bytes();
    let looks = b.len() >= 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && ts.ends_with('Z')
        && b[..4].iter().all(u8::is_ascii_digit);
    looks.then_some(rest)
}

pub const WILDCARD: &str = "<*>";

fn is_hexish(t: &str) -> bool {
    t.len() >= 7 && t.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Tokeniza por espacios y reemplaza por `<*>` lo que varía entre ejecuciones (números, hashes, duraciones…).
pub fn mask_tokens(line: &str) -> Vec<String> {
    line.split_whitespace()
        .map(|t| {
            let core = t.trim_matches(|c: char| "()[]{},;:\"'".contains(c));
            if core.chars().any(|c| c.is_ascii_digit()) || is_hexish(core) {
                WILDCARD.to_string()
            } else {
                t.to_string()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_ansi_timestamps_and_groups() {
        assert_eq!(
            normalize("2024-05-01T12:00:00.1234567Z \u{1b}[31merror\u{1b}[0m: boom"),
            "error: boom"
        );
        assert_eq!(normalize("##[group]Run cargo test"), "Run cargo test");
        assert_eq!(
            normalize("##[error]Process completed with exit code 1."),
            "error: Process completed with exit code 1."
        );
        assert_eq!(
            normalize("\u{1b}]8;;http://x\u{7}link\u{1b}]8;;\u{7}"),
            "link"
        );
        assert_eq!(normalize("10%\r50%\r100% done   "), "100% done");
        assert_eq!(normalize("2024 not a timestamp"), "2024 not a timestamp");
    }

    #[test]
    fn masks_variable_tokens() {
        assert_eq!(
            mask_tokens("Compiling serde v1.0.197 (took 2.3s) sha deadbeefcafe"),
            ["Compiling", "serde", "<*>", "(took", "<*>", "sha", "<*>"]
        );
        assert_eq!(
            mask_tokens("test api::login ... ok"),
            ["test", "api::login", "...", "ok"]
        );
    }
}
