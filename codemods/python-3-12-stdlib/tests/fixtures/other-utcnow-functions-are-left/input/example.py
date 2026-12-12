import arrow
import pendulum


class FakeDatetime:
    @classmethod
    def utcnow(cls):
        return cls.now()


stamp = arrow.utcnow()
later = pendulum.now().utcnow
