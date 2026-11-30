mod cli;
mod sha256;

use std::fs::File;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use cli::Options;

fn hash_reader<R: Read>(mut reader: R, chunk: usize) -> io::Result<[u8; 32]> {
    let mut hasher = sha256::Sha256::new();
    let mut buffer = vec![0u8; chunk];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize())
}

fn hash_input(options: &Options) -> io::Result<[u8; 32]> {
    if options.path == "-" {
        let stdin = io::stdin();
        hash_reader(stdin.lock(), options.chunk)
    } else {
        hash_reader(File::open(&options.path)?, options.chunk)
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = cli::parse_args(&args)?;
    let digest = hash_input(&options).map_err(|error| format!("{}: {}", options.path, error))?;
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}  {}", sha256::to_hex(&digest), options.path)
        .map_err(|error| error.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {}", message);
            ExitCode::FAILURE
        }
    }
}
