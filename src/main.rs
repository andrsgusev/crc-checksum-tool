//! crc: compute CRC-32 or Adler-32 checksums for files.

mod checksum;
mod error;

use std::env;
use std::fs::File;
use std::io::{BufReader, Read};
use std::process::ExitCode;

use checksum::{Adler32, Algorithm, Crc32};
use error::ChecksumError;

/// Bytes pulled from the file per read call.
const CHUNK_SIZE: usize = 64 * 1024;

const USAGE: &str = "usage: crc <file> [--algo crc32|adler32]";

/// Parsed command line options.
struct Options {
    path: String,
    algorithm: Algorithm,
}

fn parse_args(args: &[String]) -> Result<Options, ChecksumError> {
    let mut path: Option<String> = None;
    let mut algorithm = Algorithm::Crc32;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--algo" {
            let value = args
                .get(index + 1)
                .ok_or(ChecksumError::MissingArgument("value for --algo"))?;
            algorithm = Algorithm::parse(value)
                .ok_or_else(|| ChecksumError::UnknownAlgorithm(value.clone()))?;
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--algo=") {
            algorithm = Algorithm::parse(value)
                .ok_or_else(|| ChecksumError::UnknownAlgorithm(value.to_string()))?;
            index += 1;
        } else if arg.starts_with('-') {
            return Err(ChecksumError::BadUsage(arg.to_string()));
        } else if path.is_some() {
            return Err(ChecksumError::BadUsage(arg.to_string()));
        } else {
            path = Some(arg.to_string());
            index += 1;
        }
    }
    let path = path.ok_or(ChecksumError::MissingArgument("file argument"))?;
    Ok(Options { path, algorithm })
}

/// Stream the file once and keep both accumulators in sync.
fn checksum_file(path: &str, algorithm: Algorithm) -> Result<u32, ChecksumError> {
    let file = File::open(path).map_err(|err| ChecksumError::io(path, err))?;
    let mut reader = BufReader::new(file);
    let mut buffer = [0u8; CHUNK_SIZE];
    let mut crc = Crc32::new();
    let mut adler = Adler32::new();
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|err| ChecksumError::io(path, err))?;
        if read == 0 {
            break;
        }
        crc.update(&buffer[..read]);
        adler.update(&buffer[..read]);
    }
    Ok(match algorithm {
        Algorithm::Crc32 => crc.finish(),
        Algorithm::Adler32 => adler.finish(),
    })
}

fn run(args: &[String]) -> Result<(), ChecksumError> {
    let options = parse_args(args)?;
    let digest = checksum_file(&options.path, options.algorithm)?;
    println!(
        "{:<8} {:08x}  {}",
        options.algorithm.as_str(),
        digest,
        options.path
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("crc: {err}");
            eprintln!("{USAGE}");
            ExitCode::from(err.exit_code())
        }
    }
}
