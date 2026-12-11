from pydantic import PostgresDsn


def database_url(user: str, password: str, host: str, db: str) -> PostgresDsn:
    return PostgresDsn.build(
        scheme="postgresql",
        username=user,
        password=password,
        host=host,
        path=f"/{db}",
    )
