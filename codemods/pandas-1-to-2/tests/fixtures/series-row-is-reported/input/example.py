import pandas as pd

frame = pd.read_csv("frame.csv")
frame = frame.append(frame.iloc[0], ignore_index=True)
