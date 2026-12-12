from datetime import datetime, timedelta


def expires_at(minutes: int) -> datetime:
    return datetime.utcnow() + timedelta(minutes=minutes)


def is_expired(token) -> bool:
    return datetime.utcnow() >= token.expiration
