import pandas as pd

frame = pd.read_csv("frame.csv")
frame["value"].fillna(0, inplace=True)
frame["name"].replace("n/a", "", inplace=True)
