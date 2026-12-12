from datetime import datetime, timezone

import pytz

UTC = pytz.utc

created = datetime.now(timezone.utc).replace(tzinfo=None)
