import pandas as pd


def show(frame):
    for name, column in frame.iteritems():
        print(name)
