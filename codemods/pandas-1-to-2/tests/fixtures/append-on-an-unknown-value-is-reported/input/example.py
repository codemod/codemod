import pandas as pd


def extend(frame, other):
    return frame.append(other, ignore_index=True)
