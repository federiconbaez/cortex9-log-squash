//! Puertos: entrada de líneas y presentación.
use crate::domain::analysis::Analysis;
use std::fmt;

#[derive(Debug)]
pub struct PortError(pub String);

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PortError {}

pub trait LineSource {
    fn lines(&self) -> Result<Vec<String>, PortError>;
}

pub trait Renderer {
    fn render(&self, a: &Analysis, squash: bool) -> String;
}
