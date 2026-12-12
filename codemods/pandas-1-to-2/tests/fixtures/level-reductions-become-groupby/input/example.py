import pandas as pd

frame = pd.read_csv("frame.csv", index_col=[0, 1])
totals = frame.sum(level=0)
means = frame["a"].mean(level="year")
counts = frame.count(level=0)
