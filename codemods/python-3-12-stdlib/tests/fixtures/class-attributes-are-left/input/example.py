from datetime import datetime


class Clock:
    now = datetime.utcnow

    def read(self):
        return self.now()
