from datetime import UTC, datetime, timedelta


def expires_at(minutes: int) -> datetime:
    return datetime.now(UTC).replace(tzinfo=None) + timedelta(minutes=minutes)


def is_expired(token) -> bool:
    return datetime.now(UTC).replace(tzinfo=None) >= token.expiration
