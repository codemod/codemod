import pandas as pd

totals = pd.read_csv("totals.csv")
totals = totals.append({"name": "total", "value": 0}, ignore_index=True)
totals = totals.append({"name": str(totals.shape[0]), "value": 1.5, "count": 2}, ignore_index=True)
