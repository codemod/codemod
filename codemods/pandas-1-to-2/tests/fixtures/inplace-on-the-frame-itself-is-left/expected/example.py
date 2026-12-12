import pandas as pd

frame = pd.read_csv("frame.csv")
frame.fillna(0, inplace=True)
frame.rename(columns={"a": "b"}, inplace=True)
