---
description: Launch and drive the farsype TUI (cargo run) in a real pty and inspect what it rendered, without tmux.
---

# Running farsype

`farsype` is a ratatui TUI, so `cargo run` alone proves nothing useful
over a plain pipe — crossterm needs a real pty with a window size, and
reading its output needs ANSI-aware reassembly, not a raw byte dump.

There is no `tmux` in this environment (`brew install tmux` is blocked
by the sandbox). Use the Python pty driver below instead.

## Build first

```sh
cargo build
```

## Drive it

Use `scripts/screen_sim.py` (a small embedded ANSI-to-grid emulator) and
`scripts/drive.py` (the pty harness) in this skill directory:

```sh
python3 .claude/skills/farsype-run/scripts/drive.py \
  --duration 60 --words 8 --corpus common \
  --keys "a" "z" "BACKSPACE" "BACKSPACE" "ESC"
```

Each `--keys` entry is sent in turn, with a short pause and a grid
render printed after each one, so you see cursor movement and
correct/incorrect coloring step by step.

- `--corpus poetry` renders the longer classical-poetry excerpt and
  exercises line wrapping.
- `--duration 2` lets a test run to completion quickly, to inspect the
  results screen.
- `BACKSPACE` and `ESC` are the two special key names; anything else
  is sent as literal characters.

## Why a custom driver, not tmux

`pty.openpty()` + `os.fork()` + `TIOCSWINSZ` (set **before** exec, or
crossterm queries a 0x0 terminal and draws nothing) + a hand-rolled
`\x1b[row;colH` / SGR `7`/`27` (reverse video) grid emulator is enough
to see real rendered frames. Reading with a naive "block until idle"
loop will hang forever: farsype redraws roughly every 100ms even with
no input, so there is no quiet gap to wait for — read for a fixed
duration instead.
