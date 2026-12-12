import pandas as pd

frame = pd.read_csv("frame.csv")
frame["value"] = frame["value"].fillna(0)
frame["name"] = frame["name"].replace("n/a", "")
