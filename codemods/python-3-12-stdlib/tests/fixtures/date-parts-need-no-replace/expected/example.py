from datetime import UTC, datetime

today = datetime.now(UTC).date()
year = datetime.now(UTC).year
label = datetime.now(UTC).strftime("%Y-%m-%d %H:%M")
zoned = datetime.now(UTC).replace(tzinfo=None).strftime("%H:%M %Z")
