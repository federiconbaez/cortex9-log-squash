//! Fuentes de líneas: archivo, stdin o el log de un run de GitHub Actions vía `gh`.
use crate::ports::{LineSource, PortError};
use std::io::Read;
use std::process::Command;

fn split(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::to_string)
        .collect()
}

pub struct FileSource(pub String);

impl LineSource for FileSource {
    fn lines(&self) -> Result<Vec<String>, PortError> {
        if self.0 == "-" {
            let mut buf = Vec::new();
            std::io::stdin()
                .read_to_end(&mut buf)
                .map_err(|e| PortError(format!("stdin: {e}")))?;
            return Ok(split(&buf));
        }
        std::fs::read(&self.0)
            .map(|b| split(&b))
            .map_err(|e| PortError(format!("{}: {e}", self.0)))
    }
}

/// `gh run view <id> --log-failed`: pasos fallidos de un run, con el prefijo `job\tpaso\t` que se quita.
pub struct GhRun {
    pub run_id: String,
    pub repo: Option<String>,
}

impl LineSource for GhRun {
    fn lines(&self) -> Result<Vec<String>, PortError> {
        let mut cmd = Command::new("gh");
        cmd.args(["run", "view", &self.run_id, "--log-failed"]);
        if let Some(r) = &self.repo {
            cmd.args(["-R", r]);
        }
        let out = cmd
            .output()
            .map_err(|e| PortError(format!("no se pudo ejecutar gh: {e}")))?;
        if !out.status.success() {
            return Err(PortError(
                String::from_utf8_lossy(&out.stderr).trim().to_string(),
            ));
        }
        Ok(split(&out.stdout)
            .into_iter()
            .map(|l| l.splitn(3, '\t').last().unwrap_or_default().to_string())
            .collect())
    }
}
