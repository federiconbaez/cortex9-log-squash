//! Generador determinista de logs de CI sintéticos con un error sembrado y señuelos.
pub struct Scenario {
    #[allow(dead_code)]
    // lo usan el ejemplo de la demo y los mensajes de aceptación, no tests/cli.rs
    pub name: &'static str,
    pub lines: Vec<String>,
    /// Texto que identifica la línea del error sembrado.
    pub marker: &'static str,
    pub green: Vec<String>,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len() as u64) as usize]
    }
}

const CRATES: &[&str] = &[
    "serde",
    "tokio",
    "hyper",
    "error-chain",
    "anyhow",
    "regex",
    "rand",
    "syn",
    "quote",
    "clap",
    "tracing",
    "thiserror",
];
const MODS: &[&str] = &[
    "api",
    "errors",
    "parser",
    "db",
    "auth",
    "error_handling",
    "cache",
];

fn ts(i: usize) -> String {
    format!(
        "2026-12-04T11:{:02}:{:02}.{:07}Z ",
        (i / 60) % 60,
        i % 60,
        i * 7919 % 10_000_000
    )
}

fn noise(r: &mut Rng, n: usize, kind: usize) -> Vec<String> {
    let mut v = vec![
        "##[group]Run actions/checkout@v4".to_string(),
        "Syncing repository: org/app".into(),
        format!(
            "Receiving objects: 100% ({}/{}), done.",
            r.below(9000),
            r.below(9000)
        ),
        "##[endgroup]".into(),
    ];
    for i in 0..n {
        let line = match (kind + r.below(6) as usize) % 6 {
            0 => format!(
                "   Compiling {} v{}.{}.{}",
                r.pick(CRATES),
                r.below(3),
                r.below(40),
                r.below(20)
            ),
            1 => format!("test {}::case_{} ... ok", r.pick(MODS), r.below(5000)),
            2 => format!(
                "  Downloaded {} v{}.{}.{}",
                r.pick(CRATES),
                r.below(3),
                r.below(40),
                r.below(20)
            ),
            3 => format!(
                "tests/test_{}.py::test_{} PASSED [{:>3}%]",
                r.pick(MODS),
                r.below(900),
                r.below(100)
            ),
            4 => format!(
                "#{} [build {}/9] RUN pip install -r requirements.txt {:.1}s",
                r.below(30),
                r.below(9),
                r.below(900) as f64 / 10.0
            ),
            _ => match r.below(4) {
                0 => "warning: unused import: `std::fmt`".into(),
                1 => format!(
                    "npm WARN deprecated inflight@1.0.{}: This module is not supported",
                    r.below(9)
                ),
                2 => format!("{} errors, {} warnings", 0, r.below(9)),
                _ => format!(
                    "ok   github.com/org/app/{}  {}.{}s",
                    r.pick(MODS),
                    r.below(9),
                    r.below(999)
                ),
            },
        };
        v.push(format!("{}{}", ts(i), line));
    }
    v
}

pub fn scenarios() -> Vec<Scenario> {
    let seeded: &[(&str, &str, &[&str])] = &[
        ("cargo-compile", "mismatched types", &["error[E0308]: mismatched types", "  --> src/handlers/pay.rs:88:21", "expected `u64`, found `i32`"]),
        ("cargo-test-panic", "panicked at", &["thread 'auth::refresh_token' panicked at src/auth.rs:212:9:", "assertion `left == right` failed"]),
        ("npm-eresolve", "ERESOLVE", &["npm ERR! code ERESOLVE", "npm ERR! ERESOLVE unable to resolve dependency tree"]),
        ("pytest-assert", "AssertionError", &["FAILED tests/test_billing.py::test_invoice_total - AssertionError: assert 99.9 == 100.0"]),
        ("go-test-fail", "--- FAIL", &["--- FAIL: TestRetryBudget (0.31s)", "    retry_test.go:44: got 7 retries, want 3"]),
        ("docker-solve", "did not complete successfully", &["ERROR: failed to solve: process \"/bin/sh -c make build\" did not complete successfully: exit code: 2"]),
        ("jest-fail", "login.test.ts", &["FAIL src/auth/login.test.ts", "  ● Login › rejects bad password", "    expect(received).toBe(expected) // Object.is equality"]),
        ("maven-goal", "Failed to execute goal", &["[ERROR] Failed to execute goal org.apache.maven.plugins:maven-surefire-plugin:3.2.5:test (default-test)"]),
        ("tsc-type", "TS2322", &["src/api/client.ts(41,7): error TS2322: Type 'string' is not assignable to type 'number'."]),
        ("econnrefused", "ECONNREFUSED", &["Error: connect ECONNREFUSED 127.0.0.1:5432", "    at TCPConnectWrap.afterConnect [as oncomplete] (node:net:1595:16)"]),
    ];
    seeded
        .iter()
        .enumerate()
        .map(|(k, (name, marker, err))| {
            let mut r = Rng(1000 + k as u64);
            let n = 2000 + r.below(4000) as usize;
            let mut lines = noise(&mut r, n, k);
            let at = n / 2 + r.below((n / 3) as u64) as usize;
            for (j, e) in err.iter().enumerate() {
                lines.insert(at + j, format!("{}{}", ts(at + j), e));
            }
            lines.push(format!(
                "{}##[error]Process completed with exit code 1.",
                ts(n + 9)
            ));
            let mut g = Rng(9000 + k as u64);
            let mut green = noise(&mut g, 1500, k);
            green.push(format!("{}Finished in 3m 12s", ts(1600)));
            Scenario {
                name,
                lines,
                marker,
                green,
            }
        })
        .collect()
}
