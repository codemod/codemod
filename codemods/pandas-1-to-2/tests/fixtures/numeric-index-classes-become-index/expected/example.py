import pandas as pd

ids = pd.Index([1, 2, 3], dtype="int64")
weights = pd.Index([0.5, 1.5], dtype="float64")
if isinstance(ids, pd.Int64Index):
    print("int index")
