import os

from fastapi import FastAPI

app = FastAPI()


@app.on_event("startup")
async def startup():
    pass


if os.environ.get("SEED"):

    @app.on_event("startup")
    async def seed():
        pass
