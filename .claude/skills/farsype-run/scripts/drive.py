#!/usr/bin/env python3
"""Pty harness for driving the farsype TUI without tmux.

See SKILL.md in this directory for why this exists and the gotchas
(window size must be set before exec; the app redraws continuously,
so a "read until idle" loop never terminates).
"""

import argparse
import fcntl
import os
import pty
import select
import struct
import sys
import termios
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from screen_sim import Screen

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", ".."))
BIN = os.path.join(REPO_ROOT, "target", "debug", "farsype")

SPECIAL_KEYS = {
    "ESC": b"\x1b",
    "BACKSPACE": b"\x7f",
    "ENTER": b"\r",
}


def read_for(fd, duration=0.4):
    end = time.time() + duration
    buf = b""
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], max(0, end - time.time()))
        if not r:
            break
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            break
        if not chunk:
            break
        buf += chunk
    return buf


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--duration", default="60")
    parser.add_argument("--words", default="8")
    parser.add_argument("--corpus", default="common")
    parser.add_argument("--rows", type=int, default=24)
    parser.add_argument("--cols", type=int, default=80)
    parser.add_argument("--keys", nargs="*", default=["ESC"])
    parser.add_argument("--wait", type=float, default=0.4)
    args = parser.parse_args()

    if not os.path.exists(BIN):
        sys.exit(f"binary not found at {BIN} - run `cargo build` first")

    master_fd, slave_fd = pty.openpty()
    winsize = struct.pack("HHHH", args.rows, args.cols, 0, 0)
    fcntl.ioctl(slave_fd, termios.TIOCSWINSZ, winsize)

    pid = os.fork()
    if pid == 0:
        os.close(master_fd)
        os.setsid()
        fcntl.ioctl(slave_fd, termios.TIOCSCTTY, 0)
        os.dup2(slave_fd, 0)
        os.dup2(slave_fd, 1)
        os.dup2(slave_fd, 2)
        if slave_fd > 2:
            os.close(slave_fd)
        os.environ["TERM"] = "xterm-256color"
        os.execv(
            BIN,
            [
                BIN,
                "--duration", args.duration,
                "--words", args.words,
                "--corpus", args.corpus,
            ],
        )

    os.close(slave_fd)
    fd = master_fd
    screen = Screen(args.rows, args.cols)

    time.sleep(0.8)
    screen.apply(read_for(fd, 0.5))
    print("\n----- INITIAL -----")
    print(screen.render())

    for key in args.keys:
        payload = SPECIAL_KEYS.get(key, key.encode("utf-8"))
        os.write(fd, payload)
        time.sleep(args.wait)
        screen.apply(read_for(fd, args.wait))
        print(f"\n----- after {key!r} -----")
        print(screen.render())

    try:
        os.kill(pid, 9)
    except ProcessLookupError:
        pass
    try:
        os.waitpid(pid, 0)
    except ChildProcessError:
        pass
    print("\ndone")


if __name__ == "__main__":
    main()
