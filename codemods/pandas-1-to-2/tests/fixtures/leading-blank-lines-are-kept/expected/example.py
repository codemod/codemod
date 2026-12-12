

import pandas as pd

frame = pd.read_csv("frame.csv")
for name, column in frame.items():
    print(name)
