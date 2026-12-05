// Browser preview only (screenshots, claude.ai previews): REAL results of the maths helper
// (app/sidecar/maths/solver.py) for Ali's examples, copied as they came out. The app itself always asks the helper.
// Regenerate: echo each req | python3 -I app/sidecar/maths/solver.py
export const PREVIEW_MATHS: { req: Record<string, unknown>; result: Record<string, unknown> }[] = [
 {
  "req": {
   "op": "solve",
   "expr": "x^2 - 25x + 150 = 0"
  },
  "result": {
   "ok": true,
   "kind": "exact",
   "understood": [
    "x^2 - 25*x + 150 = 0"
   ],
   "answer": [
    "x = 10",
    "x = 15"
   ],
   "checked": true,
   "steps": [
    {
     "say": "zero_form",
     "math": "x^2 - 25*x + 150 = 0",
     "ok": true
    },
    {
     "say": "factor",
     "math": "(x - 15)*(x - 10) = 0",
     "ok": true
    },
    {
     "say": "each_factor",
     "math": "x - 15 = 0 or x - 10 = 0",
     "ok": true
    },
    {
     "say": "answers",
     "math": "x = 10 ; x = 15",
     "ok": true
    },
    {
     "say": "put_back",
     "math": "10 → 0 ; 15 → 0",
     "ok": true
    }
   ]
  }
 },
 {
  "req": {
   "op": "solve",
   "expr": "x^5 - x + 1 = 0"
  },
  "result": {
   "ok": true,
   "kind": "approximate",
   "understood": [
    "x^5 - x + 1 = 0"
   ],
   "answer": [
    "x ≈ -1.1673040"
   ],
   "real_count": 1,
   "complex_count": 4,
   "checked": true,
   "steps": [
    {
     "say": "zero_form",
     "math": "x^5 - x + 1 = 0",
     "ok": true
    },
    {
     "say": "no_formula",
     "math": "x^5 - x + 1 = 0 · degree 5",
     "ok": true
    },
    {
     "say": "numeric",
     "math": "x ≈ -1.1673040",
     "ok": true
    },
    {
     "say": "count",
     "math": "1 real · 4 complex",
     "ok": true
    }
   ]
  }
 },
 {
  "req": {
   "op": "integrate",
   "expr": "x*exp(x)"
  },
  "result": {
   "ok": true,
   "kind": "exact",
   "understood": [
    "∫ x*exp(x) dx"
   ],
   "answer": [
    "(x - 1)*exp(x) + C"
   ],
   "checked": true,
   "steps": [
    {
     "say": "integrand",
     "math": "x*exp(x)",
     "ok": true
    },
    {
     "say": "add_c",
     "math": "(x - 1)*exp(x) + C",
     "ok": true
    },
    {
     "say": "diff_back",
     "math": "d/dx ((x - 1)*exp(x)) = x*exp(x)",
     "ok": true
    }
   ]
  }
 },
 {
  "req": {
   "op": "solve",
   "expr": "x^2 - 25x + 144 = 0"
  },
  "result": {
   "ok": true,
   "kind": "exact",
   "understood": [
    "x^2 - 25*x + 144 = 0"
   ],
   "answer": [
    "x = 9",
    "x = 16"
   ],
   "checked": true,
   "steps": [
    {
     "say": "zero_form",
     "math": "x^2 - 25*x + 144 = 0",
     "ok": true
    },
    {
     "say": "factor",
     "math": "(x - 16)*(x - 9) = 0",
     "ok": true
    },
    {
     "say": "each_factor",
     "math": "x - 16 = 0 or x - 9 = 0",
     "ok": true
    },
    {
     "say": "answers",
     "math": "x = 9 ; x = 16",
     "ok": true
    },
    {
     "say": "put_back",
     "math": "9 → 0 ; 16 → 0",
     "ok": true
    }
   ]
  }
 }
];
