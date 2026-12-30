"""#1020 Windows. Double-click Add a folder, cancel once, then open it again.

Use a devtools build on an interactive Windows desktop. This checks actual
native dialog lifetime, so it cancels without selecting any folder.
"""
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def check(root):
    lib = root / 'library'
    (lib / '.quiet').mkdir(parents=True)
    (lib / '.quiet/preferences.json').write_text(json.dumps(dict(language='en', appearance='light',
        seen_version='9.9.9', auto_update=False, quick_hotkey=False, remote_images=False)))
    page = lib / 'Alpha.md'
    page.write_bytes(b'Keep me\n')
    script = root / 'steps'
    script.write_text("""resize 1550 1020
wait 2500
row Alpha
wait 500
key ctrl-,
wait 1200
row Sync
wait 1300
click 1202 140
wait 1300
shot settings
wait 500
click 660 820
click 660 820
wait 6700
shot retry
wait 500
click 660 820
wait 5000
row General
wait 700
shot done
quit
""")
    env = {k: v for k, v in os.environ.items() if not k.startswith(('FDL_', 'QUIET_'))}
    env.update(QUIET_MD_HOME=str(lib), QUIET_CLOUD_HOME=str(root / 'cloud'), QUIET_NO_TELEMETRY='1',
               FDL_SCRIPT=str(script), FDL_SHOTS=str(root))
    ui = ctypes.WinDLL('user32')
    dialogs = {}
    closed = [0, 0]
    with (root / 'log').open('wb') as log:
        app = subprocess.Popen([str(Path(os.environ['FDL_BIN']).resolve())], env=env, cwd=root,
                               stdout=log, stderr=subprocess.STDOUT)
        try:
            @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
            def visit(handle, phase):
                hwnd = wintypes.HWND(handle)
                pid = wintypes.DWORD()
                ui.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
                if pid.value != app.pid or not ui.IsWindowVisible(hwnd):
                    return True
                name = ctypes.create_unicode_buffer(100)
                ui.GetClassNameW(hwnd, name, len(name))
                if name.value == '#32770':
                    key = phase, handle
                    now = time.monotonic()
                    if now - dialogs.setdefault(key, now) > 1 and ui.PostMessageW(hwnd, 0x10, 0, 0):
                        dialogs[key] = float('inf')
                        closed[phase] += 1
                return True

            deadline = time.monotonic() + 45
            while app.poll() is None and time.monotonic() < deadline:
                if (root / 'settings.png').exists():
                    ui.EnumWindows(visit, int((root / 'retry.png').exists()))
                time.sleep(.1)
            assert app.wait(timeout=2) == 0, (root / 'log').read_text(errors='replace')[-900:]
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=10)
    assert (root / 'done.png').exists() and page.read_bytes() == b'Keep me\n'
    assert closed == [1, 1], f'Native dialogs per attempt: {closed}'
    print('PASS: one folder picker per attempt, cancel restored the settings window.')


if __name__ == '__main__' and sys.platform == 'win32':
    with tempfile.TemporaryDirectory(prefix='quiet-picker-') as temp:
        check(Path(temp))
