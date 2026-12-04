//! Escribe los 10 logs sintéticos (y sus corridas verdes) en demo-out/ para `make demo`.
#[path = "../tests/support/gen.rs"]
mod gen;

fn main() -> std::io::Result<()> {
    std::fs::create_dir_all("demo-out")?;
    for s in gen::scenarios() {
        std::fs::write(
            format!("demo-out/{}.log", s.name),
            s.lines.join("\n") + "\n",
        )?;
        std::fs::write(
            format!("demo-out/{}.green.log", s.name),
            s.green.join("\n") + "\n",
        )?;
        println!("{}\t{}", s.name, s.marker);
    }
    Ok(())
}
