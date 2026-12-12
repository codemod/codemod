import pandas as pd

ids = pd.read_csv("ids.csv").squeeze("columns")
frame = pd.read_csv("frame.csv")
