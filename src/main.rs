use clap::Parser;
use regex::bytes::RegexBuilder;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};

const CHUNK_SIZE: usize = 64 * 1024; // 64 KB fixed read buffer

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Regex pattern to search for
    pattern: String,

    /// Path to the file to search (supports binary & non-UTF-8 files)
    file: String,

    /// Perform case-insensitive matching
    #[arg(short, long)]
    ignore_case: bool,
}

fn search(pattern: &str, file_path: &str, ignore_case: bool) {
    let re = match RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .unicode(false)
        .build()
    {
        Ok(re) => re,
        Err(error) => {
            eprintln!("Invalid regex pattern '{pattern}': {error}");
            return;
        }
    };

    let mut file = match File::open(file_path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Problem opening file '{file_path}': {error}");
            return;
        }
    };

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    // Fixed 64 KB stack buffer for raw syscalls
    let mut chunk = [0u8; CHUNK_SIZE];
    // Carryover buffer holds partial lines split across chunk boundaries
    let mut carry: Vec<u8> = Vec::with_capacity(CHUNK_SIZE * 2);
    let mut line_num: usize = 0;

    loop {
        let bytes_read = match file.read(&mut chunk) {
            Ok(0) => break, // EOF
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                eprintln!("I/O error at line {line_num}: {error}");
                break;
            }
        };

        // Append newly read chunk onto any leftover partial line
        carry.extend_from_slice(&chunk[..bytes_read]);

        // Find the last newline in the buffer so we only process complete lines
        if let Some(last_nl) = carry.iter().rposition(|&b| b == b'\n') {
            let complete_block = &carry[..=last_nl];

            for raw_line in complete_block.split_inclusive(|&b| b == b'\n') {
                line_num += 1;

                let line = raw_line.strip_suffix(b"\n").unwrap_or(raw_line);
                let line = line.strip_suffix(b"\r").unwrap_or(line);

                if re.is_match(line) {
                    let _ = write!(out, "{line_num}: ");
                    let _ = out.write_all(line);
                    let _ = writeln!(out);
                }
            }

            // Shift any remaining incomplete line bytes to the front of `carry`
            carry.drain(..=last_nl);
        }
    }

    // Handle the final line if the file does not end with a trailing `\n`
    if !carry.is_empty() {
        line_num += 1;
        let line = carry.strip_suffix(b"\r").unwrap_or(&carry);

        if re.is_match(line) {
            let _ = write!(out, "{line_num}: ");
            let _ = out.write_all(line);
            let _ = writeln!(out);
        }
    }

    let _ = out.flush();
}

fn main() {
    let args = Args::parse();
    search(&args.pattern, &args.file, args.ignore_case);
}
