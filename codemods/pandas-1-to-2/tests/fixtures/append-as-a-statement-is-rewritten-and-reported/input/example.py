import pandas as pd

first = pd.read_csv("first.csv")
second = pd.read_csv("second.csv")
first.append(second)
