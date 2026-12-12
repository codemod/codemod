import pandas as pd


def combine(paths):
    result = pd.DataFrame()
    for path in paths:
        part = pd.read_csv(path)
        result = result.append(part, ignore_index=True)
    return result
