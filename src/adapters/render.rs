use crate::domain::analysis::{runs, Analysis};
use crate::ports::Renderer;
use std::fmt::Write;

pub struct Text;

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n - 1).collect::<String>() + "…"
    }
}

impl Renderer for Text {
    fn render(&self, a: &Analysis, squash: bool) -> String {
        let mut o = String::new();
        if squash {
            for (start, n) in runs(&a.lines) {
                let l = &a.lines[start];
                let _ = writeln!(o, "{:>6}  {}", l.no, l.text);
                if n > 1 {
                    let _ = writeln!(o, "{:>6}  ⋮ ×{} similares", "", n - 1);
                }
            }
            return o;
        }
        let _ = writeln!(o, "{} líneas → {} plantillas", a.input_lines, a.templates);
        let _ = writeln!(o, "\nlíneas destacadas:");
        if a.highlights.is_empty() {
            let _ = writeln!(
                o,
                "  (ninguna línea con palabras de falla ni plantillas nuevas)"
            );
        }
        for h in &a.highlights {
            let tag = if h.novel { " [nueva]" } else { "" };
            let rep = if h.occurrences > 1 {
                format!(" (×{})", h.occurrences)
            } else {
                String::new()
            };
            let _ = writeln!(o, "  {:>6}  {}{}{}", h.line, clip(&h.text, 140), rep, tag);
            if let Some(next) = a.lines.get(h.line) {
                if !next.text.trim().is_empty() && !a.highlights.iter().any(|o| o.line == next.no) {
                    let _ = writeln!(o, "  {:>6}  │ {}", next.no, clip(&next.text, 136));
                }
            }
        }
        let _ = writeln!(o, "\nplantillas más frecuentes:");
        for t in &a.top_templates {
            let tag = if t.novel { " [nueva]" } else { "" };
            let _ = writeln!(o, "  {:>7}×  {}{}", t.count, clip(&t.template, 120), tag);
        }
        o
    }
}

pub struct Json;

impl Renderer for Json {
    fn render(&self, a: &Analysis, _squash: bool) -> String {
        serde_json::to_string_pretty(a).expect("análisis serializable") + "\n"
    }
}
