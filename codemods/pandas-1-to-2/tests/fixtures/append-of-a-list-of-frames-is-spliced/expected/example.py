import pandas as pd

left = pd.DataFrame({"a": [1]})
right = pd.DataFrame({"a": [2]})
both = pd.concat([left, right, right], sort=False)
