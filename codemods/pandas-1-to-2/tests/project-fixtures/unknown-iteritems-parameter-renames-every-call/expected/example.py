import pandas as pd


def show(frame):
    for name, column in frame.items():
        print(name)
