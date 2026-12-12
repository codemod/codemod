import pandas as pd

ids = pd.Int64Index([1, 2, 3])
weights = pd.Float64Index([0.5, 1.5])
if isinstance(ids, pd.Int64Index):
    print("int index")
