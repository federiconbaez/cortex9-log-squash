//! Caso de uso: leer, aprender el baseline (si hay) y analizar.
use crate::domain::analysis::{analyze, learn, Analysis, Options};
use crate::ports::{LineSource, PortError};

pub fn run(
    input: &dyn LineSource,
    baseline: Option<&dyn LineSource>,
    opt: &Options,
) -> Result<Analysis, PortError> {
    let base = match baseline {
        Some(b) => Some(learn(b.lines()?.into_iter(), opt.threshold)),
        None => None,
    };
    Ok(analyze(input.lines()?.into_iter(), base.as_ref(), opt))
}
