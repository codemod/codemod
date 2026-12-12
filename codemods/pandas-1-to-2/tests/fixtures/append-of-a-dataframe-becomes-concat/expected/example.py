import pandas as pd


def combine(paths):
    result = pd.DataFrame()
    for path in paths:
        part = pd.read_csv(path)
        result = pd.concat([result, part], ignore_index=True)
    return result
