from datetime import UTC, datetime

value = datetime.fromtimestamp(datetime.now(UTC).timestamp(), UTC).replace(tzinfo=None)
