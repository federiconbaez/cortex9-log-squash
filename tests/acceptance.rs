//! Aceptación: en 10 logs sintéticos el error sembrado queda entre las 5 primeras destacadas y la lectura se comprime ≥ 20×.
mod support;
use log_squash::adapters::render::Text;
use log_squash::domain::analysis::{analyze, learn, Options};
use log_squash::ports::Renderer;

#[test]
fn seeded_error_in_top5_and_compression() {
    let opt = Options {
        top: 5,
        table: 10,
        threshold: 0.5,
    };
    let mut worst_ratio = f64::MAX;
    for s in support::gen::scenarios() {
        for with_baseline in [false, true] {
            let base = with_baseline.then(|| learn(s.green.clone().into_iter(), opt.threshold));
            let a = analyze(s.lines.clone().into_iter(), base.as_ref(), &opt);
            let rank = a.highlights.iter().position(|h| h.text.contains(s.marker));
            assert!(
                rank.is_some(),
                "{} (baseline={with_baseline}): el error no está en el top 5: {:#?}",
                s.name,
                a.highlights
            );
            let shown = Text.render(&a, false).lines().count();
            let ratio = a.input_lines as f64 / shown as f64;
            worst_ratio = worst_ratio.min(ratio);
            assert!(ratio >= 20.0, "{}: compresión {ratio:.1}×", s.name);
        }
    }
    eprintln!("peor compresión: {worst_ratio:.1}×");
}

#[test]
fn templates_stay_bounded() {
    for s in support::gen::scenarios() {
        let a = analyze(
            s.lines.clone().into_iter(),
            None,
            &Options {
                top: 5,
                table: 10,
                threshold: 0.5,
            },
        );
        assert!(
            a.templates < 80,
            "{}: {} plantillas para {} líneas",
            s.name,
            a.templates,
            a.input_lines
        );
    }
}
