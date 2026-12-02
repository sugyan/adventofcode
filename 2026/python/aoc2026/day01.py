from collections import Counter
from dataclasses import dataclass
from math import prod
from typing import Self

from aoc2026 import Day


@dataclass(frozen=True)
class Solution(Day):
    ids_by_frequency: list[int]

    @classmethod
    def parse(cls, text: str) -> Self:
        ids = map(int, text.splitlines())
        return cls(ids_by_frequency=list(dict(Counter(ids).most_common())))

    def part1(self) -> int:
        return prod(self.ids_by_frequency[:3])

    def part2(self) -> int:
        return prod(self.ids_by_frequency[-3:])


if __name__ == "__main__":
    Solution.run()
