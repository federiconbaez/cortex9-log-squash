//! Puntaje de líneas: palabras de falla × rareza de la plantilla × novedad frente a una corrida verde.
use super::drain::Drain;
use super::normalize::normalize;
use serde::Serialize;

/// Palabras de falla y su peso. Se comparan por palabra completa, sin distinguir mayúsculas;
/// `_` y `-` forman parte de la palabra, así `error_handling` o `error-chain` no cuentan.
pub const FAILURE_WORDS: &[(&str, f64)] = &[
    ("error", 3.0),
    ("errors", 1.0),
    ("failed", 3.0),
    ("failure", 2.5),
    ("fail", 2.0),
    ("panicked", 4.0),
    ("panic", 3.0),
    ("exception", 3.0),
    ("traceback", 4.0),
    ("fatal", 4.0),
    ("err", 2.5),
    ("assertionerror", 4.0),
    ("segmentation", 4.0),
    ("killed", 2.0),
    ("timeout", 2.0),
    ("denied", 2.0),
    ("cannot", 1.5),
    ("undefined", 1.5),
    ("unresolved", 2.0),
    ("refused", 2.5),
    ("eresolve", 3.0),
    ("econnrefused", 3.0),
    ("warning", 0.3),
];

/// Puntaje mínimo para destacar: una palabra débil (`errors`, peso 1) en una plantilla
/// repetida más de 16 veces queda afuera; un `error` repetido 100 veces todavía entra.
pub const MIN_SCORE: f64 = 0.25;

pub fn failure_weight(line: &str) -> f64 {
    let lower = line.to_ascii_lowercase();
    lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .filter_map(|w| FAILURE_WORDS.iter().find(|(k, _)| *k == w).map(|(_, v)| *v))
        .sum()
}

#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub no: usize,
    pub text: String,
    pub template: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Highlight {
    pub line: usize,
    pub score: f64,
    pub novel: bool,
    pub text: String,
    pub template: String,
    pub occurrences: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct TemplateRow {
    pub template: String,
    pub count: usize,
    pub first_line: usize,
    pub novel: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Analysis {
    pub input_lines: usize,
    pub templates: usize,
    pub highlights: Vec<Highlight>,
    pub top_templates: Vec<TemplateRow>,
    /// Plantillas con palabras de falla ausentes en la corrida verde.
    pub new_failure_templates: usize,
    #[serde(skip)]
    pub lines: Vec<Line>,
}

pub struct Options {
    pub top: usize,
    pub table: usize,
    pub threshold: f64,
}

pub fn analyze(
    input: impl Iterator<Item = String>,
    baseline: Option<&Drain>,
    opt: &Options,
) -> Analysis {
    let mut d = Drain::new(opt.threshold);
    let mut lines = Vec::new();
    for (i, raw) in input.enumerate() {
        let text = normalize(&raw);
        let template = d.add(&text, i + 1);
        lines.push(Line {
            no: i + 1,
            text,
            template,
        });
    }
    let novel = |tid: usize| -> bool {
        baseline.is_some_and(|b| {
            b.lookup(&d.templates[tid].text()).is_none()
                && b.lookup(&lines[d.templates[tid].first_line - 1].text)
                    .is_none()
        })
    };
    let novel_by_tpl: Vec<bool> = (0..d.templates.len()).map(novel).collect();

    // Una entrada por plantilla: su línea de mayor puntaje.
    let mut best: Vec<Option<(f64, usize)>> = vec![None; d.templates.len()];
    for l in &lines {
        let Some(t) = l.template else { continue };
        let kw = failure_weight(&l.text);
        let rarity = 1.0 / (d.templates[t].count as f64).sqrt();
        let nov = if novel_by_tpl[t] { 4.0 } else { 1.0 };
        // Sólo compiten líneas con señal: palabras de falla o plantilla ausente del baseline.
        if kw == 0.0 && !novel_by_tpl[t] {
            continue;
        }
        let score = kw.max(0.5) * rarity * nov;
        if best[t].is_none_or(|(s, _)| score > s) {
            best[t] = Some((score, l.no));
        }
    }
    let mut ranked: Vec<(usize, f64, usize)> = best
        .iter()
        .enumerate()
        .filter_map(|(t, b)| b.map(|(s, no)| (t, s, no)))
        .filter(|&(_, s, _)| s >= MIN_SCORE)
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)));
    let highlights = ranked
        .iter()
        .take(opt.top)
        .map(|&(t, score, no)| Highlight {
            line: no,
            score: (score * 1000.0).round() / 1000.0,
            novel: novel_by_tpl[t],
            text: lines[no - 1].text.clone(),
            template: d.templates[t].text(),
            occurrences: d.templates[t].count,
        })
        .collect();
    let mut by_count: Vec<usize> = (0..d.templates.len()).collect();
    by_count.sort_by(|a, b| {
        d.templates[*b]
            .count
            .cmp(&d.templates[*a].count)
            .then(a.cmp(b))
    });
    let top_templates = by_count
        .iter()
        .take(opt.table)
        .map(|&t| TemplateRow {
            template: d.templates[t].text(),
            count: d.templates[t].count,
            first_line: d.templates[t].first_line,
            novel: novel_by_tpl[t],
        })
        .collect();
    let new_failure_templates = (0..d.templates.len())
        .filter(|&t| {
            novel_by_tpl[t] && failure_weight(&lines[d.templates[t].first_line - 1].text) >= 2.0
        })
        .count();
    Analysis {
        input_lines: lines.len(),
        templates: d.templates.len(),
        highlights,
        top_templates,
        new_failure_templates,
        lines,
    }
}

/// Construye el modelo de plantillas de una corrida verde.
pub fn learn(input: impl Iterator<Item = String>, threshold: f64) -> Drain {
    let mut d = Drain::new(threshold);
    for (i, raw) in input.enumerate() {
        d.add(&normalize(&raw), i + 1);
    }
    d
}

/// Bloques consecutivos con la misma plantilla: (primera línea, cantidad).
pub fn runs(lines: &[Line]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        match out.last_mut() {
            Some((start, n))
                if lines[*start].template.is_some() && lines[*start].template == l.template =>
            {
                *n += 1
            }
            _ => out.push((i, 1)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options {
            top: 3,
            table: 5,
            threshold: 0.5,
        }
    }

    #[test]
    fn word_matching_is_whole_word() {
        assert!(failure_weight("error[E0308]: mismatched types") >= 3.0);
        assert_eq!(failure_weight("terror movie"), 0.0);
        assert_eq!(
            failure_weight("ok app/error_handling 2s; Compiling error-chain v0.12"),
            0.0
        );
        assert!(failure_weight("npm ERR! code ERESOLVE") > 5.0);
    }

    #[test]
    fn rare_error_beats_frequent_decoy() {
        let mut input: Vec<String> = (0..500)
            .map(|i| format!("test errors::case_{i} ... ok"))
            .collect();
        input.insert(250, "thread 'main' panicked at src/lib.rs:10:5".into());
        let a = analyze(input.into_iter(), None, &opts());
        assert_eq!(a.highlights[0].line, 251);
        assert!(a.highlights[0].text.contains("panicked"));
    }

    #[test]
    fn weak_words_in_frequent_templates_are_not_highlighted() {
        let input: Vec<String> = (0..50).map(|i| format!("{i} errors, 2 warnings")).collect();
        assert!(analyze(input.into_iter(), None, &opts())
            .highlights
            .is_empty());
    }

    #[test]
    fn novelty_against_baseline() {
        let green: Vec<String> = vec![
            "warning: unused variable x".into(),
            "Finished release".into(),
        ];
        let base = learn(green.into_iter(), 0.5);
        let red: Vec<String> = vec![
            "warning: unused variable y".into(),
            "error: linker failed".into(),
        ];
        let a = analyze(red.into_iter(), Some(&base), &opts());
        assert!(a.highlights[0].novel && a.highlights[0].text.contains("linker"));
        assert_eq!(a.new_failure_templates, 1);
        assert!(
            !a.highlights
                .iter()
                .find(|h| h.text.contains("unused"))
                .unwrap()
                .novel
        );
    }

    #[test]
    fn runs_collapse_consecutive_templates() {
        let a = analyze(
            ["a 1", "a 2", "a 3", "b", "a 4"]
                .iter()
                .map(|s| s.to_string()),
            None,
            &opts(),
        );
        assert_eq!(runs(&a.lines), vec![(0, 3), (3, 1), (4, 1)]);
    }
}
