import pandas as pd

frame = pd.read_csv("frame.csv")
print(frame.index.is_monotonic, frame["a"].is_monotonic)
