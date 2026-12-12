import pandas as pd

frame = pd.read_csv("frame.csv", index_col=[0, 1])
totals = frame.groupby(level=0, sort=False).sum()
means = frame["a"].groupby(level="year", sort=False).mean()
counts = frame.count(level=0)
