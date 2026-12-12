import pandas as pd

ids = pd.read_csv("ids.csv", squeeze=True)
frame = pd.read_csv("frame.csv", squeeze=False)
