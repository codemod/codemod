import pandas as pd

frame = pd.read_csv("frame.csv")
frame["code"] = frame["code"].str.replace(r"\d+", "", regex=True)
frame["code"] = frame["code"].str.replace("(a)", r"\1\1", regex=True)
