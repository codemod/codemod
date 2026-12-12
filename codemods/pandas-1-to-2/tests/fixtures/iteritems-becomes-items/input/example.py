import pandas as pd

frame = pd.read_csv("frame.csv")
for name, column in frame.iteritems():
    print(name, column.sum())
for label, value in frame["a"].iteritems():
    print(label, value)
