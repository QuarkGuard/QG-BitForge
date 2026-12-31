use qg_bitforge::{generate, OutputFormat};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = generate(256)?;
    println!("{}", token.format(OutputFormat::Hex));
    Ok(())
}
