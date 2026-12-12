import pandas.util.testing as tm

frame = tm.makeDataFrame()
tm.assert_frame_equal(frame, frame)
