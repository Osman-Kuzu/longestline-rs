# longestline-rs
Finds and reports the first longest line in one local UTF-8 text file.
## What it does
The CLI prints `<line number> <length in Unicode characters> <content>` for the first longest line. Ties keep the first matching line. Blank lines count as length 0, and the length uses Unicode characters rather than bytes. An empty file prints `longestline-rs: none`. Success, including an empty file, exits 0; a missing, unreadable, or invalid UTF-8 file exits 1; the wrong argument count prints usage to stderr and exits 2.
## Quick start
```
cargo run --quiet -- sample.txt
```
```
3 32 This is the longest sample line.
```
The output identifies line 3, its 32 Unicode-character length, and its content. The command reads one local file and makes no network requests.
## Tests
```
cargo test -j 1
```
Rust standard library only.
## Roadmap
Further work is tracked in [ROADMAP.md](ROADMAP.md), including optional output formats.
