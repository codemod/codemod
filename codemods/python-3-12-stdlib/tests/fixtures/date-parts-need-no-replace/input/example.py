from datetime import datetime

today = datetime.utcnow().date()
year = datetime.utcnow().year
label = datetime.utcnow().strftime("%Y-%m-%d %H:%M")
zoned = datetime.utcnow().strftime("%H:%M %Z")
