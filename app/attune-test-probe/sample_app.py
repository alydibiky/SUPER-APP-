"""A tiny made-up Budgets + Tasks app that behaves like a phone for the probe: it answers `dump()` with the same XML
format Android's `uiautomator dump` writes, and reacts to taps at screen positions. Not Attune: example only.
`bug` makes it misbehave on purpose so the report has something to find:
  "" (works) · "adds_tenth" (Save adds a tenth of the amount) · "no_update" (Save doesn't change the total)
  · "task_lost" (a new task never appears) · "no_save" (the Save button is missing on the Add screen).
"""
from decimal import Decimal
from xml.sax.saxutils import quoteattr

PKG = "org.example.budgets"


def money(d: Decimal) -> str:
    return f"{d:,.2f}" if d != d.to_integral_value() else f"{int(d):,}"


class SampleApp:
    def __init__(self, total=Decimal(1000), bug=""):
        self.total, self.bug = Decimal(total), bug
        self.tasks = ["Call the workshop"]
        self.screen, self.field = "home", ""
        self.shots, self.taps = [], 0

    # what is on each screen: (text, content-desc, resource-id, class, clickable, action)
    def _items(self):
        btn = "android.widget.Button"
        tv = "android.widget.TextView"
        if self.screen == "home":
            return [("Home", "", "title", tv, False, None), ("Budgets", "", "go_budgets", btn, True, "budgets"),
                    ("Tasks", "", "go_tasks", btn, True, "tasks")]
        if self.screen == "budgets":
            return [("Budgets", "", "title", tv, False, None), ("Site materials", "", "name", tv, False, None),
                    (f"Total: {money(self.total)} EGP", "", "total", tv, False, None), ("Add", "", "add", btn, True, "add"),
                    ("", "Back", "back", "android.widget.ImageButton", True, "home")]
        if self.screen == "add":
            out = [("Add expense", "", "title", tv, False, None),
                   (self.field, "", "amount", "android.widget.EditText", True, None)]
            if self.bug != "no_save":
                out.append(("Save", "", "save", btn, True, "save"))
            return out + [("Cancel", "", "cancel", btn, True, "budgets")]
        if self.screen == "tasks":
            return [("Tasks", "", "title", tv, False, None)] + [(t, "", "task", tv, False, None) for t in self.tasks] + \
                   [("Add task", "", "add_task", btn, True, "add_task"), ("", "Back", "back", "android.widget.ImageButton", True, "home")]
        if self.screen == "add_task":
            return [("New task", "", "title", tv, False, None), (self.field, "", "task_title", "android.widget.EditText", True, None),
                    ("Save", "", "save", btn, True, "save_task"), ("Cancel", "", "cancel", btn, True, "tasks")]
        raise AssertionError(self.screen)

    def _boxes(self):
        return [(it, (40, 200 + i * 160, 1040, 320 + i * 160)) for i, it in enumerate(self._items())]

    # ---- the device interface the probe uses
    def start(self, package):
        self.screen, self.field = "home", ""

    def dump(self) -> str:
        rows = []
        for i, ((text, desc, rid, cls, click, _), (x1, y1, x2, y2)) in enumerate(self._boxes()):
            focused = "true" if cls.endswith("EditText") else "false"
            rows.append(f'<node index="{i}" text={quoteattr(text)} resource-id="{PKG}:id/{rid}" class="{cls}" package="{PKG}" '
                        f'content-desc={quoteattr(desc)} checkable="false" checked="false" clickable="{str(click).lower()}" '
                        f'enabled="true" focusable="{str(click).lower()}" focused="{focused}" scrollable="false" '
                        f'long-clickable="false" password="false" selected="false" bounds="[{x1},{y1}][{x2},{y2}]" />')
        return ("<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation=\"0\">"
                f'<node index="0" text="" resource-id="" class="android.widget.FrameLayout" package="{PKG}" content-desc="" '
                f'clickable="false" focused="false" bounds="[0,0][1080,2400]">' + "".join(rows) + "</node></hierarchy>")

    def tap(self, x, y):
        self.taps += 1
        for (text, desc, rid, cls, click, act), (x1, y1, x2, y2) in self._boxes():
            if x1 <= x <= x2 and y1 <= y <= y2:
                if act == "save":
                    amt = Decimal(self.field.replace(",", "") or 0)
                    if self.bug == "adds_tenth":
                        amt = amt / 10
                    if self.bug != "no_update":
                        self.total += amt
                    act = "budgets"
                elif act == "save_task":
                    if self.bug != "task_lost" and self.field:
                        self.tasks.append(self.field)
                    act = "tasks"
                if act:
                    self.screen, self.field = act, ""
                return

    def text(self, s):
        if self.screen in ("add", "add_task"):
            self.field += s

    def back(self):
        self.screen, self.field = {"add": "budgets", "add_task": "tasks"}.get(self.screen, "home"), ""

    def screenshot(self, path):
        self.shots.append(path)
