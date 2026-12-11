from pydantic import BaseSettings


class Settings(BaseSettings):
    debug: bool = False
    database_url: str

    class Config:
        env_prefix = "APP_"
        env_file = ".env"
        case_sensitive = True
