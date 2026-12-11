import json
from typing import Counter, DefaultDict, Deque, OrderedDict


def tally(words: Deque[str]) -> Counter[str]:
    by_letter: DefaultDict[str, int] = DefaultDict(int)
    ordered: OrderedDict[str, int] = OrderedDict()
    return Counter(words)
