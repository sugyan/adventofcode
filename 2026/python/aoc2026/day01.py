from collections import Counter
from dataclasses import dataclass
from math import prod
from typing import Self

from aoc2026 import Day


@dataclass(frozen=True)
class Day01(Day):
    counter: Counter[int]

    @classmethod
    def parse(cls, text: str) -> Self:
        return cls(counter=Counter(map(int, text.splitlines())))

    def part1(self) -> int:
        return prod(id for id, _ in self.counter.most_common(3))

    def part2(self) -> int:
        return prod(id for id, _ in self.counter.most_common()[:-4:-1])


if __name__ == "__main__":
    Day01.run()
