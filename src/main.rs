use qg_bitforge::{generate, OutputFormat, MAX_BIT_LENGTH};
use std::{env, process::ExitCode};

fn usage() {
    eprintln!(
        "Usage: qg-bitforge --bits <1..{MAX_BIT_LENGTH}> [--format hex|base64|binary]\n\
         Example: qg-bitforge --bits 256 --format hex"
    );
}

fn parse_args() -> Result<(usize, OutputFormat), String> {
    let mut args = env::args().skip(1);
    let mut bits: Option<usize> = None;
    let mut format = OutputFormat::Hex;
    let mut format_was_set = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bits" => {
                if bits.is_some() {
                    return Err("duplicate --bits option".into());
                }
                let value = args.next().ok_or("--bits requires a value")?;
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| "--bits must be a positive integer")?;
                if parsed == 0 || parsed > MAX_BIT_LENGTH {
                    return Err(format!("--bits must be between 1 and {MAX_BIT_LENGTH}"));
                }
                bits = Some(parsed);
            }
            "--format" => {
                if format_was_set {
                    return Err("duplicate --format option".into());
                }
                format_was_set = true;
                let value = args.next().ok_or("--format requires a value")?;
                format = match value.as_str() {
                    "hex" => OutputFormat::Hex,
                    "base64" => OutputFormat::Base64,
                    "binary" => OutputFormat::Binary,
                    _ => return Err("format must be hex, base64, or binary".into()),
                };
            }
            "--help" | "-h" => return Err(String::new()),
            _ => return Err(format!("unknown option: {arg}")),
        }
    }

    let bits = bits.ok_or("--bits is required")?;
    Ok((bits, format))
}

fn run() -> Result<(), String> {
    let (bits, format) = parse_args()?;
    let value = generate(bits).map_err(|error| error.to_string())?;
    println!("{}", value.format(format));
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.is_empty() => {
            usage();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            usage();
            ExitCode::FAILURE
        }
    }
}
