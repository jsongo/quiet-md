"""Markdown files opened from outside (the Finder's Open With, a double-click, the command line):
with Quiet running each gets a window of its own, browser-like, not a tab of the window in front
(the user's call, 2026-12-15, after the group report of 2026-12-10 had made them tabs).

In one scratch library, played three times: with the app running, two files handed over as the
system hands them (`openfile`) each get a window (one tab each, the text taking the keyboard), and
one handed over again brings its window forward, no new tab or window (shot `again`); started with
a file on the command line, the main window shows it in place of its page, no tab added; started
with that file again, the same.

Build with --features devtools (any profile). FDL_BIN selects the build; QUIET_KEEP_TEST_DIRS=1
keeps the shots.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
from hlib import scratch_dir

here = Path(__file__).resolve().parent
repo = here.parent.parent
binary = os.environ.get("FDL_BIN") or str(repo / "target" / "release" / "quiet_md")
work = scratch_dir("quiet-open-outside-")
lib = work / "lib"
shutil.copytree(here / "lib_clean", lib)
ext = work / "ext"
ext.mkdir()
for name in ("alpha", "beta", "gamma"):
    (ext / f"{name}.md").write_text(f"# {name.title()}\n\n{name} text\n")


def play(name, steps, *args):
    script = work / f"{name}.txt"
    script.write_text("wait 3000\n" + steps + "\nquit\n")
    env = {"HOME": os.path.expanduser("~"), "QUIET_MD_HOME": str(lib), "FDL_SCRIPT": str(script),
           "FDL_SHOTS": str(work), "PATH": "/opt/homebrew/bin:/usr/bin:/bin"}
    log = work / f"{name}.log"
    code = subprocess.run([binary, *args], env=env, cwd=work, stdout=open(log, "w"), stderr=subprocess.STDOUT).returncode
    text = log.read_text(errors="replace")
    tabs = [l for l in text.splitlines() if l.startswith("devtools: tabs")]
    if code or any("typing false" in l for l in tabs):
        sys.exit(f"{name}: exit {code}, {tabs}; see {log}")
    print(f"ok  {name}: {'; '.join(tabs)}")


a, b, g = (ext / f"{n}.md" for n in ("alpha", "beta", "gamma"))
play("running", f"openfile {a}\nwait 1500\nwindows 2\nwindow 1\ntabs 1\nshowing alpha\n"
     f"openfile {b}\nwait 1500\nwindows 3\nwindow 2\ntabs 1\nshowing beta\n"
     f"openfile {a}\nwait 1500\nwindows 3\nwindow 1\nshowing alpha\ntabs 1\nwait 1000")
play("started-with-a-file", "wait 1000\ntabs 1\nshowing gamma\nwindows 1", str(g))
play("started-with-it-again", "wait 1000\ntabs 1\nshowing gamma\nwindows 1", str(g))
print(f"all passed ({work})")
