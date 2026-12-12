import pandas as pd

frame = pd.read_csv("frame.csv")
labels = frame.columns.append(pd.Index(["extra"]))
