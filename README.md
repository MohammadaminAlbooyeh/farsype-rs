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
- Word-mode and poetry-mode corpora, with line wrapping for long text
- WPM, CPM and accuracy stats at the end of each test
- Optional theme colors via a config file

## Install

```sh
cargo install farsype
```

## Usage

```sh
farsype --duration 60 --corpus poetry
farsype --duration 30 --words 25 --corpus common
```

| Flag | Default | Meaning |
|---|---|---|
| `--duration` / `-d` | `30` | Test length in seconds |
| `--words` / `-w` | `25` | Word count for word-mode tests |
| `--corpus` / `-c` | `common` | `common` (random word list) or `poetry` (classical excerpt) |

## Configuration

Theme colors can be overridden in `~/.config/farsype/config.toml`:

```toml
default_duration_secs = 30
default_corpus = "common"

[theme]
correct = "green"
incorrect = "red"
untyped = "darkgray"
```

A missing or malformed config file falls back to the defaults above rather
than failing to start.

## How it works

The hard part of this project isn't the TUI shell — it's making a
right-to-left, cursively-shaped script behave correctly under per-keystroke,
interactive editing, which is a fundamentally different problem than
rendering a finished paragraph of bidi text.

```mermaid
flowchart TD
    A["CLI args\n(clap)"] --> B["corpus::load\nword list or poetry text"]
    B --> C["bidi::reshape::reshape\nlogical letters to joined\npresentation forms"]
    C --> D["App::new\nbuilds target Vec&lt;char&gt;"]
    D --> E["bidi::cursor::CursorState\nunicode-bidi levels\nto visual order"]

    subgraph loop["Input loop (app.rs)"]
        direction TB
        F["keystroke"] --> G{"char matches\ntarget[logical]?"}
        G -->|yes| H["CharResult::Correct"]
        G -->|no| I["CharResult::Incorrect"]
        H --> J["cursor.advance()"]
        I --> J
        K["backspace"] --> L["cursor.retreat()"]
    end

    E --> loop
    J --> M["ui::typing_view::render\nwalks render_order(),\ncolors + reverse-video cursor"]
    L --> M
    M --> N{"test finished?\n(timeout or all typed)"}
    N -->|no| F
    N -->|yes| O["stats::Stats\nWPM / CPM / accuracy"]
    O --> P["ui::results_view::render"]
```

Two modules carry the real technical weight:

- **`src/bidi/reshape.rs`** — maps isolated Persian letters to their
  contextual initial/medial/final/isolated forms, the same transform
  `arabic-reshaper` does for Arabic, done natively so it can run on every
  keystroke with no latency. Non-Persian characters (Latin, digits,
  punctuation) pass through untouched, which is what makes mixed
  Persian/English/digit text reshape correctly.
- **`src/bidi/cursor.rs`** — `unicode-bidi` resolves embedding levels for a
  *finished* paragraph; this module keeps a simple logical counter for input
  handling (how many characters have been typed) and derives the visual
  column from those levels only at render time, so the cursor can jump
  backwards into an RTL run or forwards into an embedded LTR fragment (an
  English word, a year like `2026`) exactly as a real editor would.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo bench
```

To actually launch and drive the TUI (not just run its test suite) in an
environment without `tmux`, see
[`.claude/skills/farsype-run/SKILL.md`](.claude/skills/farsype-run/SKILL.md)
— it wraps a small pty-based driver that sets the terminal size before exec
and reads for a fixed duration rather than "until idle" (farsype redraws
continuously, so an idle-wait loop never returns).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
