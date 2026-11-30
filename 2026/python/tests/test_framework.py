import sys
from dataclasses import dataclass
from io import StringIO
from typing import Self

import pytest

from aoc2026 import Day


@dataclass(frozen=True)
class Sample(Day):
    nums: list[int]

    @classmethod
    def parse(cls, text: str) -> Self:
        return cls([int(line) for line in text.splitlines()])

    def part1(self) -> int:
        return sum(self.nums)

    def part2(self) -> str:
        return ",".join(map(str, reversed(self.nums)))


INPUT = "1\n2\n3\n"


@pytest.mark.parametrize(
    ("args", "expected"),
    [
        ([], "Part 1: 6\nPart 2: 3,2,1\n"),
        (["part1"], "Part 1: 6\n"),
        (["part2"], "Part 2: 3,2,1\n"),
    ],
)
def test_run(
    args: list[str],
    expected: str,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.setattr(sys, "argv", ["sample", *args])
    monkeypatch.delenv("AOC_TIME", raising=False)
    Sample.run(StringIO(INPUT))
    captured = capsys.readouterr()
    assert captured.out == expected
    assert captured.err == ""


def test_run_reads_stdin(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(sys, "argv", ["sample"])
    monkeypatch.setattr(sys, "stdin", StringIO(INPUT))
    Sample.run()
    assert capsys.readouterr().out == "Part 1: 6\nPart 2: 3,2,1\n"


def test_run_with_timing(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(sys, "argv", ["sample"])
    monkeypatch.setenv("AOC_TIME", "1")
    Sample.run(StringIO(INPUT))
    captured = capsys.readouterr()
    assert captured.out == "Part 1: 6\nPart 2: 3,2,1\n"
    assert captured.err.count("ms)\n") == 2
