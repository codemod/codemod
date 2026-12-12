import pandas as pd

scores = pd.read_csv("scores.csv")
scores = scores.append({"name": "x"})
