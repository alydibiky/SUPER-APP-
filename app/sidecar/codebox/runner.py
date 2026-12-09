# The locked code box's inside part (C-AI, C-U1). Runs the AI's code (main.py in the box's folder).
#
# Two walls keep Ali's laptop safe:
#   1. The operating system (the real wall): on Windows an AppContainer (no network unless allowed,
#      no access to Ali's files) inside a Job Object (time, memory, one process); on Linux bubblewrap.
#      That part lives in app/codebox (Rust).
#   2. This file (a second wall, in case the first is ever misconfigured): limits on memory, CPU time
#      and file size (Linux), and an audit hook that refuses, before they happen: starting programs,
#      loading native code (ctypes), network use (unless allowed), and writing or deleting anything
#      outside the box's own "out" folder and temp folder. (Code may add its own audit hook; Python
#      never lets a new hook remove or skip this one, so that is not a way out.)
#
# Usage (by the app only): python -I runner.py <box folder>   (the limits are in <box folder>/limits.json)
import json
import os
import runpy
import sys
import traceback

BOX = os.path.realpath(sys.argv[1])
with open(os.path.join(BOX, "limits.json"), encoding="utf-8") as f:
    LIMITS = json.load(f)
OUT = os.path.join(BOX, "out")
TMP = os.path.join(BOX, "tmp")
NET = bool(LIMITS.get("network"))

# --- wall 2a: resource limits (POSIX only; Windows uses the Job Object) ---
try:
    import resource

    mem = int(LIMITS.get("memory_mb", 1024)) * 1024 * 1024
    cpu = int(LIMITS.get("seconds", 10)) + 1
    for what, value in ((resource.RLIMIT_AS, mem), (resource.RLIMIT_CPU, cpu), (resource.RLIMIT_FSIZE, 50 * 1024 * 1024)):
        resource.setrlimit(what, (value, value))  # hard = soft: the code can't raise it back
except Exception:  # noqa: BLE001 (Windows has no `resource`)
    pass

os.makedirs(OUT, exist_ok=True)
os.makedirs(TMP, exist_ok=True)
os.environ["TMPDIR"] = os.environ["TEMP"] = os.environ["TMP"] = TMP
import tempfile  # noqa: E402

tempfile.tempdir = TMP


def _inside(path, *roots):
    try:
        p = os.path.realpath(os.fsdecode(path) if not isinstance(path, int) else "")
    except Exception:  # noqa: BLE001
        return False
    return any(p == r or p.startswith(r + os.sep) for r in roots)


NEVER = {
    "subprocess.Popen", "os.system", "os.exec", "os.posix_spawn", "os.spawn", "os.fork", "os.forkpty",
    "os.startfile", "os.kill", "os.killpg", "ctypes.dlopen", "ctypes.dlsym", "ctypes.cdata",
    "_winapi.CreateProcess", "pty.spawn",
    "webbrowser.open", "winreg.OpenKey", "winreg.CreateKey", "winreg.SetValue",
}
NO_IMPORT = {"ctypes", "_ctypes", "_posixsubprocess", "_winapi", "winreg", "_winreg", "msvcrt", "pty"}
NET_EVENTS = {"socket.connect", "socket.bind", "socket.getaddrinfo", "socket.sendto", "socket.__new__", "urllib.Request", "http.client.connect"}
CHANGE = {"os.remove", "os.rename", "os.rmdir", "os.mkdir", "os.chmod", "os.chown", "os.link", "os.symlink", "os.truncate", "os.utime", "shutil.rmtree", "shutil.copyfile", "shutil.move"}
WRITE_FLAGS = os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_APPEND | os.O_TRUNC
started = False


def Refused(why):  # a plain PermissionError, so the AI reads a normal Python error and can fix its code
    return PermissionError(why)


def guard(event, args):
    if not started:
        return
    if event in NEVER:
        raise Refused(f"the locked box doesn't allow {event}")
    if event == "import" and args and str(args[0]).split(".")[0] in NO_IMPORT:
        # "not found", not PermissionError: Python's own modules try such imports and carry on without them
        # (shutil, which pathlib loads: try: import _winapi / except ImportError), so normal code keeps working
        # while the module itself still never loads.
        raise ModuleNotFoundError(f"the locked box doesn't allow the module {args[0]}", name=str(args[0]))
    if event in NET_EVENTS and not NET:
        raise Refused("no internet in the locked box (ask Ali first)")
    if event == "open" and len(args) >= 3:
        path, mode, flags = args[0], args[1], args[2] or 0
        writing = (isinstance(mode, str) and any(c in mode for c in "wax+")) or bool(flags & WRITE_FLAGS)
        if writing and not isinstance(path, int) and not _inside(path, OUT, TMP):
            raise Refused(f"writing is allowed only in the box's out folder, not {path}")
    if event in CHANGE and args and not all(_inside(a, OUT, TMP) for a in args[:2] if isinstance(a, (str, bytes, os.PathLike))):
        raise Refused(f"changing files is allowed only in the box's out folder ({event})")


# --- one line end everywhere: print and text files end lines with "\n" on Windows too ---
# (Windows Python writes "\r\n" by default; the app, its checks and Linux would then see different
# text from the same code. A file opened with its own newline= keeps what the code asked for.)
import builtins  # noqa: E402
import io  # noqa: E402

for _s in (sys.stdout, sys.stderr):
    try:
        _s.reconfigure(newline="\n")
    except Exception:  # noqa: BLE001
        pass
_open = io.open


def _open_one_end(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None):
    if newline is None and "b" not in mode and any(c in mode for c in "wax"):
        newline = "\n"
    return _open(file, mode, buffering, encoding, errors, newline, closefd, opener)


builtins.open = io.open = _open_one_end  # io.open too: pathlib's write_text uses it

sys.dont_write_bytecode = True
sys.addaudithook(guard)
os.chdir(BOX)
sys.path.insert(0, BOX)
started = True
try:
    runpy.run_path(os.path.join(BOX, "main.py"), run_name="__main__")
except SystemExit as e:
    code = e.code if isinstance(e.code, int) else (0 if e.code is None else 1)
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(code)
except BaseException:  # noqa: BLE001
    traceback.print_exc(limit=6)
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(1)
sys.stdout.flush()
sys.stderr.flush()
os._exit(0)
