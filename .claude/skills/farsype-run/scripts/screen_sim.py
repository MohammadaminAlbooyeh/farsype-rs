"""Minimal ANSI terminal emulator: tracks a character grid plus
reverse-video state from the subset of escape sequences ratatui/
crossterm emit (cursor positioning, SGR reverse-video on/off). Not a
general terminal emulator — just enough to inspect farsype's frames.
"""

import re

CSI_RE = re.compile(r"\x1b\[([0-9;?]*)([A-Za-z])")


class Screen:
    def __init__(self, rows=24, cols=80):
        self.rows, self.cols = rows, cols
        self.grid = [[" "] * cols for _ in range(rows)]
        self.reverse = [[False] * cols for _ in range(rows)]
        self.r, self.c = 0, 0
        self.rev = False

    def apply(self, data: bytes):
        text = data.decode("utf-8", errors="replace")
        i, n = 0, len(text)
        while i < n:
            m = CSI_RE.match(text, i)
            if m:
                params, cmd = m.group(1), m.group(2)
                if cmd == "H":
                    parts = params.split(";") if params else ["1", "1"]
                    row = int(parts[0]) if parts[0] else 1
                    col = int(parts[1]) if len(parts) > 1 and parts[1] else 1
                    self.r, self.c = row - 1, col - 1
                elif cmd == "m":
                    if params == "7":
                        self.rev = True
                    elif params == "27":
                        self.rev = False
                i = m.end()
                continue
            ch = text[i]
            i += 1
            if ch in ("\r", "\n"):
                continue
            if 0 <= self.r < self.rows and 0 <= self.c < self.cols:
                self.grid[self.r][self.c] = ch
                self.reverse[self.r][self.c] = self.rev
            self.c += 1

    def render(self) -> str:
        lines = []
        for r in range(self.rows):
            parts = []
            for c in range(self.cols):
                ch = self.grid[r][c]
                parts.append(f"[{ch}]" if self.reverse[r][c] else ch)
            lines.append("".join(parts))
        while lines and lines[-1].strip() == "":
            lines.pop()
        return "\n".join(lines)
