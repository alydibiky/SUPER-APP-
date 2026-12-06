"""S-U5: a second, separate calculation of every strength-test answer, from the question text alone.
Run: STRENGTH_DUMP=<dir> cargo test --test strength test_set ; python3 -I scripts/strength_answers.py <dir>/strength_questions.jsonl
The coding questions are really run. Any difference with Rust's answer is printed and fails."""
import json, re, sys, io, contextlib
from fractions import Fraction as F

E = str.maketrans("٠١٢٣٤٥٦٧٨٩", "0123456789")
def ints(t): return [int(x) for x in re.findall(r"-?\d+", t.translate(E).replace("−", "-"))]
def fmt(x):
    x = F(x); r = round(x * 100) / F(100)
    s = f"{float(r):.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s

def solve(q):
    a, l, t = q["area"], q["level"], q["text"]
    if a == "maths":
        if l == 1: x, y = ints(t); return [fmt(x + y)]
        if l == 2: x, y = re.findall(r"\d+", t); return [fmt(int(x) * int(y))]
        if l == 3: p, b = ints(t); return [fmt(F(p * b, 100))]
        if l == 4:
            m = re.match(r"Solve for x: (\d+)x ([+−]) (\d+) = (-?\d+)", t); A, sg, B, C = int(m[1]), m[2], int(m[3]), int(m[4])
            B = B if sg == "+" else -B; return [fmt(F(C - B, A))]
        m = re.search(r"x \+ y = (-?\d+), (\d+)x − y = (-?\d+)", t); s, A, d = int(m[1]), int(m[2]), int(m[3])
        x = F(s + d, A + 1); return [fmt(x), fmt(s - x)]
    if a == "arabic":
        n = ints(t)
        if l == 1: return [fmt(n[0] + n[1])]
        if l == 2: return [fmt(n[0] * n[1])]
        if l == 3: return [fmt(F(n[1] * (100 - n[0]), 100))]
        if l == 4: return [fmt(n[1] - n[0] + 1)]
        return [fmt(F(n[0] * n[1] * n[2] * 114, 100))]
    if a == "documents":
        no = re.search(r"Q-(\d+)", t)[1]; client = re.search(r"Client: (.+)", t)[1]
        d, rate = map(int, re.search(r"(\d+) days × (\d+) KWD", t).groups()); tr = int(re.search(r"Transport, 1 × (\d+)", t)[1])
        return [[], [no], [str(d)], [fmt(d * rate + tr)], [fmt(F((d * rate + tr) * 105, 100))]][l - 1] if l > 1 else ("words", client)
    if a == "coding":
        code = t.split("```python\n")[1].split("```")[0]
        out = io.StringIO()
        with contextlib.redirect_stdout(out): exec(code, {})
        return [fmt(int(out.getvalue().strip()))]
    # crane
    if l == 1:
        m = re.search(r"a (\d+) t load with (\d+)\.(\d+) t", t); return [fmt(int(m[1]) + F(f"{m[2]}.{m[3]}"))]
    if l == 2:
        cap = int(re.search(r"is (\d+) t", t)[1]); hook = F(re.search(r"hook load is ([\d.]+) t", t)[1]); return [fmt(hook * 100 / cap)]
    if l == 3: rate, days, mob = ints(t); return [fmt(rate * days + mob)]
    if l == 4:
        c1, r1, c2, r2, rx = map(int, re.search(r"gives (\d+) t at (\d+) m and (\d+) t at (\d+) m.*capacity at (\d+) m", t).groups())
        return [fmt(c1 + F(c2 - c1, r2 - r1) * (rx - r1))]
    legs, w = map(int, re.search(r"A (\d+)-leg sling lifts (\d+) t", t).groups())
    return [fmt(F(w, legs) / F(1, 2))]  # each leg: W / (n · sin 30°)

bad = 0; n = 0
for line in open(sys.argv[1], encoding="utf-8"):
    q = json.loads(line); n += 1
    got = solve(q)
    want = ("words", q["words"][0][0]) if q["words"] else q["numbers"]
    if got != want:
        bad += 1
        if bad <= 10: print("DIFF", q["area"], q["level"], repr(q["text"][:90]), "python:", got, "rust:", want)
print(f"strength answers: {n} questions, {bad} different")
sys.exit(1 if bad else 0)
