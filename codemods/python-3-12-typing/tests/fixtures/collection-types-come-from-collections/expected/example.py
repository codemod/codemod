import json
from collections import Counter, OrderedDict, defaultdict, deque


def tally(words: deque[str]) -> Counter[str]:
    by_letter: defaultdict[str, int] = defaultdict(int)
    ordered: OrderedDict[str, int] = OrderedDict()
    return Counter(words)
