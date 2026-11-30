import os
import sys
from abc import ABC, abstractmethod
from collections.abc import Callable
from time import perf_counter
from typing import Self, TextIO

type Answer = int | str


class Day(ABC):
    """Parsed puzzle input. Subclasses are meant to be `@dataclass(frozen=True)`."""

    @classmethod
    @abstractmethod
    def parse(cls, text: str) -> Self: ...

    @abstractmethod
    def part1(self) -> Answer: ...

    @abstractmethod
    def part2(self) -> Answer: ...

    @classmethod
    def run(cls, io: TextIO | None = None) -> None:
        """Parse `io` (stdin by default) and print the answers.

        Pass `part1` or `part2` as the first argument to run only that part.
        Set the `AOC_TIME` environment variable to print each part's elapsed time
        to stderr.
        """
        part = sys.argv[1] if len(sys.argv) > 1 else None
        solution = cls.parse((sys.stdin if io is None else io).read())
        if part != "part2":
            _report(1, solution.part1)
        if part != "part1":
            _report(2, solution.part2)


def _report(part: int, solve: Callable[[], Answer]) -> None:
    start = perf_counter()
    answer = solve()
    elapsed = perf_counter() - start
    print(f"Part {part}: {answer}")
    if "AOC_TIME" in os.environ:
        print(f"  ({elapsed * 1000:.3f}ms)", file=sys.stderr)
