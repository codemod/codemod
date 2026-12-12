from fastapi import FastAPI

from .config import lifespan

app = FastAPI()


@app.on_event("startup")
async def startup():
    lifespan.begin()
