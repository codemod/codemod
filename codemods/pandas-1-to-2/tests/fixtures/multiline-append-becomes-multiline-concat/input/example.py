import pandas as pd

first = pd.read_csv("first.csv")
second = pd.read_csv("second.csv")
combined = first.append(
    second,
    ignore_index=True,
)
