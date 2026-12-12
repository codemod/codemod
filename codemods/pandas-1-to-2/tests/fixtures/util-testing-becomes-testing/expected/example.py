import pandas as pd
import pandas.testing as tm
from pandas.testing import assert_series_equal


def check(left, right):
    tm.assert_frame_equal(left, right)
    assert_series_equal(left["a"], right["a"])
    pd.testing.assert_index_equal(left.index, right.index)
