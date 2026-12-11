from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    debug: bool = False
    database_url: str

    model_config = SettingsConfigDict(env_prefix="APP_", env_file=".env", case_sensitive=True)
