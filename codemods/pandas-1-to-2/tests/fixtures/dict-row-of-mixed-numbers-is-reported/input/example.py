import pandas as pd

scores = pd.read_csv("scores.csv")
scores = scores.append({"a": 1, "b": 2.5}, ignore_index=True)
