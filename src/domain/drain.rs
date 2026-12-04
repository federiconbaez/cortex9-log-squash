//! Drain en streaming: agrupa líneas en plantillas con un árbol de profundidad fija.
use super::normalize::{mask_tokens, WILDCARD};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub id: usize,
    pub tokens: Vec<String>,
    pub count: usize,
    pub first_line: usize,
}

impl Template {
    pub fn text(&self) -> String {
        self.tokens.join(" ")
    }
}

pub struct Drain {
    /// Similitud mínima (posiciones iguales / largo) para unirse a una plantilla.
    pub threshold: f64,
    /// Máximo de plantillas por hoja antes de crear una comodín por primer token.
    pub max_children: usize,
    groups: HashMap<(usize, String), Vec<usize>>,
    pub templates: Vec<Template>,
}

impl Drain {
    pub fn new(threshold: f64) -> Self {
        Self {
            threshold,
            max_children: 100,
            groups: HashMap::new(),
            templates: Vec::new(),
        }
    }

    /// Fracción de posiciones compatibles. Un comodín de la plantilla es compatible con un token
    /// que también llegó enmascarado (ambos variables); frente a un token concreto no suma, para que
    /// una plantilla muy general no absorba todo lo de su largo.
    /// Devuelve también la cantidad de comodines (desempate: preferir la plantilla más general).
    fn similarity(tpl: &[String], toks: &[String]) -> (f64, usize) {
        let mut eq = 0;
        let mut wild = 0;
        for (a, b) in tpl.iter().zip(toks) {
            if a == WILDCARD {
                wild += 1;
            }
            if a == b {
                eq += 1;
            }
        }
        (eq as f64 / tpl.len().max(1) as f64, wild)
    }

    /// Agrega una línea normalizada y devuelve el id de su plantilla.
    pub fn add(&mut self, line: &str, line_no: usize) -> Option<usize> {
        let toks = mask_tokens(line);
        if toks.is_empty() {
            return None;
        }
        let first = if toks[0] == WILDCARD {
            WILDCARD.to_string()
        } else {
            toks[0].clone()
        };
        let key = (toks.len(), first);
        let cands = self.groups.entry(key.clone()).or_default();
        let mut best: Option<(usize, f64, usize)> = None;
        for &id in cands.iter() {
            let (sim, wild) = Self::similarity(&self.templates[id].tokens, &toks);
            let better = match best {
                None => true,
                Some((_, bs, bw)) => sim > bs || (sim == bs && wild > bw),
            };
            if better {
                best = Some((id, sim, wild));
            }
        }
        // Una línea de un solo token sólo se une si es idéntica.
        let threshold = if toks.len() == 1 { 1.0 } else { self.threshold };
        match best {
            Some((id, sim, _)) if sim + 1e-9 >= threshold => {
                let t = &mut self.templates[id];
                for (a, b) in t.tokens.iter_mut().zip(&toks) {
                    if a != b {
                        *a = WILDCARD.to_string();
                    }
                }
                t.count += 1;
                Some(id)
            }
            _ => {
                let id = self.templates.len();
                self.templates.push(Template {
                    id,
                    tokens: toks,
                    count: 1,
                    first_line: line_no,
                });
                let cands = self.groups.entry(key).or_default();
                if cands.len() < self.max_children {
                    cands.push(id);
                }
                Some(id)
            }
        }
    }

    /// Plantilla que reconocería esta línea, sin modificar el estado (para comparar contra un baseline).
    pub fn lookup(&self, line: &str) -> Option<&Template> {
        let toks = mask_tokens(line);
        let first = if toks.first().map(String::as_str) == Some(WILDCARD) {
            WILDCARD.to_string()
        } else {
            toks.first()?.clone()
        };
        let cands = self.groups.get(&(toks.len(), first))?;
        let threshold = if toks.len() == 1 { 1.0 } else { self.threshold };
        cands
            .iter()
            .map(|&id| (id, Self::similarity(&self.templates[id].tokens, &toks).0))
            .filter(|(_, s)| *s >= threshold)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| &self.templates[id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similar_lines_share_template() {
        let mut d = Drain::new(0.5);
        let a = d.add("Compiling serde v1.0.1", 1).unwrap();
        let b = d.add("Compiling tokio v1.38.0", 2).unwrap();
        let c = d.add("error[E0308]: mismatched types", 3).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(d.templates[a].text(), "Compiling <*> <*>");
        assert_eq!(d.templates[a].count, 2);
    }

    #[test]
    fn counts_are_conserved() {
        let mut d = Drain::new(0.5);
        let lines = ["a b c", "a b d", "x y", "", "a q c", "x y", "single"];
        let n = lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| d.add(l, i))
            .count();
        assert_eq!(d.templates.iter().map(|t| t.count).sum::<usize>(), n);
        assert_eq!(n, 6);
    }

    #[test]
    fn lookup_does_not_mutate() {
        let mut d = Drain::new(0.5);
        d.add("test a::b ... ok", 1);
        let before = d.templates.clone();
        assert!(d.lookup("test c::d ... ok").is_some());
        assert!(d.lookup("totally different line here").is_none());
        assert_eq!(d.templates, before);
    }
}
