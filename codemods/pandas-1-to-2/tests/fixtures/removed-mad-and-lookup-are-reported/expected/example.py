import pandas as pd

frame = pd.read_csv("frame.csv")
spread = frame.mad()
picked = frame.lookup([0, 1], ["a", "b"])
