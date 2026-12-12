import pandas as pd

frame = pd.read_csv("frame.csv")
frame.to_csv("out.csv", line_terminator="\n")
