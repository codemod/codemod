import pandas as pd

frame = pd.read_csv("frame.csv")
for name, column in frame.items():
    print(name, column.sum())
for label, value in frame["a"].items():
    print(label, value)
