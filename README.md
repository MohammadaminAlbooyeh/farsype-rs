# farsype

A terminal typing test (TUI) with native Persian (Farsi) right-to-left support.

`farsype` is built from the ground up to correctly handle Persian text: letter
reshaping (initial/medial/final/isolated forms), right-to-left layout, and a
real-time cursor that stays correct even when Persian text is mixed with
Latin words or digits — something existing terminal typing tools don't
attempt.

## Features

- Real-time typing test in your terminal (built on `ratatui` + `crossterm`)
- Correct Persian letter shaping, implemented natively in Rust (no Python
  dependency, no per-keystroke latency)
- Bidi-aware cursor logic for mixed RTL/LTR text, built on `unicode-bidi`
- Word-mode and poetry-mode corpora
- WPM, CPM and accuracy stats at the end of each test

## Install

```sh
cargo install farsype
```

## Usage

```sh
farsype --duration 60 --corpus poetry
```

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
