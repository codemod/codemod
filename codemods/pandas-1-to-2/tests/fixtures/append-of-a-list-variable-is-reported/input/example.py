import pandas as pd

frames = [pd.read_csv(path) for path in ["a.csv", "b.csv"]]
first = pd.read_csv("first.csv")
combined = first.append(frames, ignore_index=True)
