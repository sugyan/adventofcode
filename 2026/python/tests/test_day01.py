from aoc2026.day01 import Solution

INPUT = """\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""


def test_part1() -> None:
    assert Solution.parse(INPUT).part1() == 186276


def test_part2() -> None:
    assert Solution.parse(INPUT).part2() == 193050
