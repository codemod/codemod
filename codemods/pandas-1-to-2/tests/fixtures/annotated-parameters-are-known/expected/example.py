from typing import Optional

import pandas as pd


def show(frame: pd.DataFrame, extra: Optional[pd.Series] = None):
    for name, column in frame.items():
        print(name)
    if extra is not None:
        print(list(extra.items()))
