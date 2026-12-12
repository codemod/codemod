import pandas as pd

frames = []
frames.append(pd.read_csv("a.csv"))


def add(collection, item):
    collection.append(item, inplace=True)
    collection.append(item)
