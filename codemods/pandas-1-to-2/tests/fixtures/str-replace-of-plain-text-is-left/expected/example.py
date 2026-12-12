import pandas as pd

frame = pd.read_csv("frame.csv")
frame["name"] = frame["name"].str.replace(".", "_").str.replace("old", "new")
frame["name"] = frame["name"].str.replace(r"\s", " ", regex=False)
