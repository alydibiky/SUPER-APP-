"""Tests for pack_python_windows.py with tiny stand-in files (same rules as the real lock):
a wrong fingerprint is refused, unsafe archive paths are refused, offline needs every file, wheels are
unpacked completely (RECORD), pip and tests are left out, and the real lock is well formed."""
import base64
import hashlib
import io
import json
import pathlib
import random
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import pack_python_windows as P  # noqa: E402


def zbytes(files):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w") as z:
        for name, data in files.items():
            z.writestr(name, data)
    return b.getvalue()


def nupkg(extra=None):
    files = {f"tools/{f}": b"x" for f in ("python.exe", "python313.dll", "vcruntime140.dll", "LICENSE.txt", "Lib/os.py", "DLLs/_ctypes.pyd", "DLLs/_sqlite3.pyd")}
    files["tools/Lib/site-packages/pip/__init__.py"] = b"pip"
    files["tools/Lib/site-packages/pip-26.2.2.dist-info/RECORD"] = b""
    files["python.nuspec"] = b"<x/>"
    files.update(extra or {})
    return zbytes(files)


def wheel(name, ver, files, data=None):
    dist = f"{name}-{ver}.dist-info"
    all_files = dict(files)
    for k, v in (data or {}).items():
        all_files[f"{name}-{ver}.data/{k}"] = v
    rec = [f"{k},," for k in files] + [f"{dist}/METADATA,,", f"{dist}/RECORD,,"]
    all_files[f"{dist}/METADATA"] = b"Name: x"
    all_files[f"{dist}/RECORD"] = "\n".join(rec).encode()
    return zbytes(all_files)


class Pack(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp())
        self.cache = self.tmp / "cache"
        self.cache.mkdir()
        self.helpers = P.SIDECAR  # the real helpers are copied

    def lock(self, wheels, nup):
        (self.cache / "python.3.13.17.nupkg").write_bytes(nup)
        lw = []
        for fname, data in wheels.items():
            (self.cache / fname).write_bytes(data)
            lw.append({"file": fname, "url": "https://invalid.example/" + fname, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data)})
        lock = {"python": {"version": "3.13.17", "url": "https://invalid.example/p.nupkg", "sha512_base64": base64.b64encode(hashlib.sha512(nup).digest()).decode()}, "wheels": lw}
        p = self.tmp / "lock.json"
        p.write_text(json.dumps(lock))
        return p

    def test_packs_and_checks(self):
        w = {"demo-1.0-py3-none-any.whl": wheel("demo", "1.0", {"demo/__init__.py": b"A=1", "demo/x.pyd": b"\0"}, {"purelib/demo_extra.py": b"B=2", "data/share/man/demo.1": b"man", "scripts/demo": b"#!"})}
        lp = self.lock(w, nupkg())
        out = self.tmp / "out"
        r = P.pack(out, self.cache, True, lp)
        site = out / "python" / "Lib" / "site-packages"
        self.assertTrue((site / "demo" / "x.pyd").is_file())
        self.assertTrue((site / "demo_extra.py").is_file())          # .data/purelib goes in
        self.assertFalse(list(out.rglob("demo.1")))                   # manual page left out
        self.assertFalse((site / "pip").exists())                     # pip left out
        self.assertFalse(list((out / "sidecar").rglob("test_*.py")))  # tests left out
        self.assertTrue((out / "sidecar" / "maths" / "solver.py").is_file())
        # only the package's tools/ folder becomes python/ (found by a deliberate bug that survived)
        self.assertEqual(sorted(x.name for x in (out / "python").iterdir()),
                         ["DLLs", "LICENSE.txt", "Lib", "SUPERAPP_PACKED.json", "python.exe", "python313.dll", "vcruntime140.dll"])
        self.assertEqual(r["wheels"], {"demo-1.0-py3-none-any.whl": ["demo", "demo-1.0.dist-info", "demo_extra.py"]})
        # packing again gives the same folder (old one replaced, nothing left over)
        (out / "python" / "stray.txt").write_text("old")
        P.pack(out, self.cache, True, lp)
        self.assertFalse((out / "python" / "stray.txt").exists())

    def test_wrong_fingerprint_is_refused(self):
        lp = self.lock({"demo-1.0-py3-none-any.whl": wheel("demo", "1.0", {"demo/__init__.py": b""})}, nupkg())
        (self.cache / "demo-1.0-py3-none-any.whl").write_bytes(b"changed")
        with self.assertRaisesRegex(P.PackError, "not in the cache"):
            P.pack(self.tmp / "out", self.cache, True, lp)

    def test_unsafe_paths_are_refused(self):
        for bad in ("../evil.py", "/abs.py", "C:/x.py", "a/../../b.py"):
            with self.assertRaises(P.PackError, msg=bad):
                P.safe_target(self.tmp, bad)
        lp = self.lock({"demo-1.0-py3-none-any.whl": wheel("demo", "1.0", {"../../evil.py": b"x"})}, nupkg())
        with self.assertRaisesRegex(P.PackError, "unsafe"):
            P.pack(self.tmp / "out", self.cache, True, lp)
        self.assertFalse((self.tmp / "evil.py").exists())

    def test_missing_part_fails_the_check(self):
        # a wheel whose RECORD names a file that is not in it
        bad = zbytes({"demo/__init__.py": b"", "demo-1.0.dist-info/RECORD": b"demo/__init__.py,,\ndemo/lost.py,,"})
        lp = self.lock({"demo-1.0-py3-none-any.whl": bad}, nupkg())
        with self.assertRaisesRegex(P.PackError, "lost.py missing"):
            P.pack(self.tmp / "out", self.cache, True, lp)
        # Python without its DLL
        n = nupkg()
        z = zipfile.ZipFile(io.BytesIO(n))
        smaller = zbytes({i.filename: z.read(i) for i in z.infolist() if not i.filename.endswith("python313.dll")})
        lp = self.lock({}, smaller)
        with self.assertRaisesRegex(P.PackError, "python313.dll"):
            P.pack(self.tmp / "out", self.cache, True, lp)

    def test_random_wheels(self):
        """500 random wheels: every file ends up exactly once, with its bytes."""
        r = random.Random(20261207)
        for k in range(500):
            files = {}
            for _ in range(r.randint(1, 6)):
                name = f"pkg{k}/" + "/".join(r.choice(["a", "b", "ب", "sub dir", "x.y"]) for _ in range(r.randint(0, 2))) + f"/{r.randint(0, 9)}.py"
                files[name.replace("//", "/")] = bytes(r.randrange(256) for _ in range(r.randint(0, 40)))
            lp = self.lock({f"pkg{k}-1.0-py3-none-any.whl": wheel(f"pkg{k}", "1.0", files)}, nupkg())
            out = self.tmp / f"o{k % 3}"
            P.pack(out, self.cache, True, lp)
            site = out / "python" / "Lib" / "site-packages"
            for name, data in files.items():
                self.assertEqual((site / name).read_bytes(), data, (k, name))
            for f in self.cache.glob("pkg*.whl"):
                f.unlink()

    def test_every_helper_the_app_uses(self):
        """Every sidecar folder the app's Rust code looks for (exe_dir/sidecar/<x>/…) is packed into the installer.
        Found 2026-12-11: pdf/ and transcribe/ were looked for but never packed, so the installed app couldn't find
        the PDF helper or the chat-export reader."""
        import re
        src = (P.ROOT / "app" / "desktop" / "src-tauri" / "src")
        used = set()
        for f in src.glob("*.rs"):
            used |= set(re.findall(r'join\("sidecar"\)\.join\("([a-z_]+)"\)', f.read_text(encoding="utf-8")))
        self.assertTrue({"pdf", "library", "support"} <= used, used)
        self.assertEqual(sorted(used - set(P.HELPERS)), [], "looked for by the app but not packed")

    def test_real_lock_is_well_formed(self):
        lock = json.loads(P.LOCK.read_text())
        self.assertEqual(lock["python"]["version"].split(".")[:2], ["3", "13"])
        self.assertEqual(len(base64.b64decode(lock["python"]["sha512_base64"])), 64)
        req = (P.SIDECAR / "requirements.txt").read_text().lower()
        names = set()
        for w in lock["wheels"]:
            self.assertRegex(w["sha256"], "^[0-9a-f]{64}$")
            self.assertTrue(w["url"].startswith("https://files.pythonhosted.org/"))
            self.assertTrue(w["file"].endswith(("-win_amd64.whl", "-none-any.whl")), w["file"])
            name, ver = w["file"].split("-")[:2]
            names.add(name.lower().replace("_", "-"))
            pin = f"{name.lower().replace('_', '-')}=={ver}"
            # every Windows file is the version requirements.txt pins (Pillow: 13.0.0 vs .post1, said in the lock)
            self.assertTrue(pin in req.replace("_", "-") or (name == "pillow" and ver == "13.0.0"), pin)
        pinned = {l.split("==")[0].strip().replace("_", "-") for l in req.splitlines() if "==" in l and not l.startswith("#")}
        self.assertEqual(pinned, names, "every pinned library has a Windows file, and nothing more")


if __name__ == "__main__":
    unittest.main()
