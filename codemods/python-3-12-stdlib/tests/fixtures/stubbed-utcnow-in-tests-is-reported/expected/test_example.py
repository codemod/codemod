import datetime
from unittest import mock

from app import expires


@mock.patch("app.datetime")
def test_expires(mock_datetime):
    mock_datetime.utcnow.return_value = datetime.datetime(2020, 1, 1)
    assert expires() == datetime.datetime(2020, 1, 1, 1)
