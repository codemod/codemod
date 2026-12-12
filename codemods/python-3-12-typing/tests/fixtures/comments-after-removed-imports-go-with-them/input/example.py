import math
from typing import List  # noqa: I001


def roots(values: List[float]) -> List[float]:
    return [math.sqrt(v) for v in values]
