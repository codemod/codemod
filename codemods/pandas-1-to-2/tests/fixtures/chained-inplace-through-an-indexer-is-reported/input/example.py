import pandas as pd

frame = pd.read_csv("frame.csv")
frame.loc[:, "value"].fillna(0, inplace=True)
frame.value.fillna(0, inplace=True)
frame["value"].dropna(inplace=True)
