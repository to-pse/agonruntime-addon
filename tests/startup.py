# Copyright (c) 2026 Tobias Erichsen
# SPDX-License-Identifier: MIT
"""Check the standalone runtime fixture against the AGONZONE startup cases."""

import subprocess as sp
import json
import sys
from pathlib import Path

if not __debug__ or len(sys.argv) != 3:
    sys.exit("Use make adl with Python assertions enabled.")
r, fixture = map(Path, sys.argv[1:])
ok = b"\r\nOk   \r\n"
err = b"\r\nQuit \r\n"
abort = b"\r\nAbort\r\n"


def run(name, path, cmds):
    log = sp.check_output([r / "trace", path, *cmds], timeout=30, text=True)
    (r / (name + ".trace")).write_text(log)
    out = []
    for cmd, line in zip(cmds, log.splitlines(), strict=True):
        ev, term, files, st = line.split("\t")
        out.append(
            (
                ev.split(),
                bytes(json.loads(term)),
                {k: bytes(v) for k, v in json.loads(files).items()},
                json.loads(st),
            )
        )
    return out


formatted = b"format 305419896 16777215 OK"
cases = [
    ("n", b"CBASA" + ok, b"old"),
    ("e", b"CBASA" + err, b"old"),
    ("h", b"CBASA" + err, b"old"),
    ("n >out", ok, b"CBASA"),
    ("e >out", err, b"CBASA"),
    ("i <in >>out", ok, b"oldI\r\nX"),
    ("f", b"FCB" + b"A" * 32 + ok, b"old"),
    ("g >out", ok, b"FCB" + b"A" * 31),
    ("s", err, b"old"),
    ("x", err, b"old"),
    ("z", abort, b"old"),
    ("t", formatted + ok, b"old"),
    ("t >out", ok, formatted),
    ("p", b"\x17\x01\x00\x17\x01\x01" + ok, b"old"),
    ("n", b"CBASA" + ok, b"old"),
]
fail = [
    ":n <bad", ":n >bad", ":n <in >bad", ":n >out <bad",
    ":n >out >>bad", ":n <in <bad", ":n >", ":n >>bad",
]
faults = [
    "close:n <in >out", "flush:n <in >out", "close:n >out", "close:n >out >>other",
]
cmds = [":" + x[0] for x in cases] + fail + faults + [":n"]
results = run("fixture", fixture, cmds)
for (cmd, t, f), (ev, term, files, st) in zip(cases, results[:len(cases)], strict=True):
    assert (term, files["out"]) == (t, f), (cmd, term, files)
    assert "main:" + cmd[0] in ev, (cmd, ev)
    if cmd == "h":
        assert "end:1192961" in ev
for cmd, (ev, term, files, st) in zip(cmds, results, strict=True):
    assert ev.count("cleanup") == int(">" in cmd or "<" in cmd), (cmd, ev)
    if cmd in fail:
        assert not any(e.startswith("main:") for e in ev) and term == err and "exit:1" in ev, (cmd, ev)
    if cmd in faults:
        assert ev.count("fault") == 1 and term == err and "end:1" in ev, (cmd, ev)
        if "<in" in cmd:
            assert "close:1" in ev and "close:2" in ev
        if "other" in cmd:
            assert not any("other" in e for e in ev)
    for j, event in enumerate(ev):
        if event.startswith("flush:") and event != "flush:128":
            assert ev[j + 1 + (ev[j + 1] == "fault")] == "close:" + event.split(":")[1]
assert results[-1] == results[0]
print(f"ADL PASS: {len(cmds)} starts, 260 setflag cases")
