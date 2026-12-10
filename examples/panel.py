"""Pure status-panel command reducer; inputs are already tokenized."""
import sys
import unittest
from dataclasses import dataclass


@dataclass(frozen=True)
class PanelError:
    position: int
    kind: str
    token: str | None = None


def run_panel(tokens):
    current = 0
    for pos, token in enumerate(tokens, 1):
        if token == "inc":
            if current == 9:
                return PanelError(pos, "full")
            current += 1
        elif token == "dec":
            if current == 0:
                return PanelError(pos, "underflow")
            current -= 1
        elif token == "reset":
            current = 0
        else:
            return PanelError(pos, "unknown", token)
    return current


def report(result):
    if isinstance(result, PanelError):
        suffix = "" if result.token is None else " " + result.token
        return f"error {result.position}: {result.kind}{suffix}"
    return f"ok: {result}"


class Checks(unittest.TestCase):
    def test_empty_and_success(self):
        self.assertEqual(run_panel([]), 0)
        self.assertEqual(run_panel(["inc", "inc", "dec"]), 1)

    def test_underflow_stops_batch(self):
        self.assertEqual(run_panel(["inc", "reset", "dec", "inc"]),
                         PanelError(3, "underflow"))

    def test_unknown_stops_before_reset(self):
        self.assertEqual(run_panel(["inc", "?", "reset"]),
                         PanelError(2, "unknown", "?"))

    def test_capacity_and_reset(self):
        self.assertEqual(run_panel(["inc"] * 10), PanelError(10, "full"))
        self.assertEqual(run_panel(["inc"] * 9 + ["reset"]), 0)


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        unittest.main(argv=[sys.argv[0]])
    else:
        for tokens in (["inc", "inc", "dec"], ["inc", "reset", "dec", "inc"],
                       ["inc", "?", "reset"], ["inc"] * 10):
            print(report(run_panel(tokens)))
