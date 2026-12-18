# rustgrep

A fast, memory-safe command-line `grep` clone written in Rust. It reads files using a fixed **64 KB chunk buffer** and matches raw byte slices (`&[u8]`) via `regex::bytes`, allowing it to search both UTF-8 text and arbitrary binary files without panicking on invalid UTF-8 sequences.

---

## Features

* **Fixed-Chunk Buffered I/O (`64 KB`):** Minimizes OS `read()` syscalls while safely stitching lines split across chunk boundaries using a carryover buffer.
* **Binary & Non-UTF-8 Safe:** Uses `regex::bytes::RegexBuilder` (`unicode(false)`) to search raw byte streams without UTF-8 validation overhead or crashes on binary files.
* **Cross-Platform Line Endings:** Strips both Unix (`\n`) and Windows (`\r\n`) line endings before matching so regex `$` anchors behave consistently.
* **POSIX `grep` Exit Codes:**
  * `0`: One or more matching lines found.
  * `1`: No matches found.
  * `2`: Error encountered (invalid regex syntax, missing file, or I/O failure).

---

## Project Structure

```text
rustgrep/
├── Cargo.toml             # Project manifest & dependencies
├── src/
│   └── main.rs            # CLI entry point, fixed-chunk search engine & unit tests
└── tests/
    └── cli_tests.rs       # End-to-end CLI integration tests (assert_cmd)
```

---

## Installation & Build

Ensure you have [Rust and Cargo](https://rustup.rs/) installed, then build the release binary:

```bash
cargo build --release
```

The compiled executable will be located at `./target/release/rustgrep`.

---

## Usage

```bash
rustgrep [OPTIONS] <PATTERN> <FILE>
```

### Arguments & Options

| Flag / Argument | Description |
| :--- | :--- |
| `<PATTERN>` | Regular expression pattern to search for |
| `<FILE>` | Path to the target text or binary file |
| `-i`, `--ignore-case` | Perform case-insensitive matching |
| `-h`, `--help` | Print help information |
| `-V`, `--version` | Print version information |

### Examples

**Basic regex search:**
```bash
cargo run --release -- "ERROR|WARN" app.log
```

**Case-insensitive search (`-i`):**
```bash
cargo run --release -- -i "connection timed out" server.log
```

**Search inside a binary file:**
```bash
cargo run --release -- "SECRET_KEY=\d+" firmware.bin
```

---

## Running Tests

Run both unit tests (`src/main.rs`) and CLI integration tests (`tests/cli_tests.rs`):

```bash
cargo test
```

Run only the CLI integration test suite:

```bash
cargo test --test cli_tests
```

---

## How It Works Under the Hood

1. **Chunk Reading:** Reads raw bytes from disk in `65,536`-byte (`64 KB`) blocks into a reusable buffer (`chunk`).
2. **Boundary Stitching:** Appends valid bytes (`&chunk[..bytes_read]`) onto a carryover vector (`carry`).
3. **Complete Line Processing:** Finds the last newline (`\n`) in `carry`, evaluates every complete line against the compiled byte regex, prints `{line_num}: <matched_line>`, and drains processed bytes (`carry.drain(..=last_nl)`).
4. **EOF Flush:** Any leftover partial line remaining in `carry` after reaching End-of-File is evaluated before exiting.