use clap::{Parser, ValueEnum};
use log_squash::adapters::render::{Json, Text};
use log_squash::adapters::source::{FileSource, GhRun};
use log_squash::app::run;
use log_squash::domain::analysis::Options;
use log_squash::ports::{LineSource, Renderer};
use std::process::ExitCode;

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

/// Comprime un log de CI en plantillas y pone arriba las líneas raras o nuevas.
///
/// Ejemplos:
///   log-squash build.log
///   gh run view 123 --log | log-squash -
///   log-squash --gh-run 123 --baseline green.log --fail-if-new
///   log-squash build.log --squash | less
#[derive(Parser)]
#[command(version, verbatim_doc_comment)]
struct Cli {
    /// Archivo de log o "-" para stdin
    #[arg(default_value = "-")]
    input: String,
    /// Log de una corrida verde: lo que no aparezca ahí se marca [nueva]
    #[arg(long)]
    baseline: Option<String>,
    /// Leer los pasos fallidos de un run de GitHub Actions (requiere gh)
    #[arg(long)]
    gh_run: Option<String>,
    /// Repositorio para --gh-run (owner/repo)
    #[arg(long)]
    repo: Option<String>,
    /// Cantidad de líneas destacadas
    #[arg(long, default_value_t = 8)]
    top: usize,
    /// Filas de la tabla de plantillas
    #[arg(long, default_value_t = 10)]
    table: usize,
    /// Similitud mínima para agrupar (0..1)
    #[arg(long, default_value_t = 0.5)]
    threshold: f64,
    /// Mostrar el log completo con bloques repetidos colapsados
    #[arg(long)]
    squash: bool,
    /// Salir con 2 si aparecen plantillas de falla que no estaban en el baseline
    #[arg(long)]
    fail_if_new: bool,
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if !(0.0..=1.0).contains(&cli.threshold) {
        eprintln!("error: --threshold debe estar entre 0 y 1");
        return ExitCode::from(1);
    }
    let input: Box<dyn LineSource> = match &cli.gh_run {
        Some(id) => Box::new(GhRun {
            run_id: id.clone(),
            repo: cli.repo.clone(),
        }),
        None => Box::new(FileSource(cli.input.clone())),
    };
    let baseline = cli.baseline.clone().map(FileSource);
    let opt = Options {
        top: cli.top,
        table: cli.table,
        threshold: cli.threshold,
    };
    let a = match run(
        input.as_ref(),
        baseline.as_ref().map(|b| b as &dyn LineSource),
        &opt,
    ) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let r: &dyn Renderer = match cli.format {
        Format::Text => &Text,
        Format::Json => &Json,
    };
    print!("{}", r.render(&a, cli.squash));
    if cli.fail_if_new && a.new_failure_templates > 0 {
        eprintln!(
            "{} plantilla(s) de falla nuevas respecto del baseline",
            a.new_failure_templates
        );
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
