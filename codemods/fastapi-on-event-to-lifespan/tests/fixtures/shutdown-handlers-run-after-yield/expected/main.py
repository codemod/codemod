from contextlib import asynccontextmanager

from fastapi import FastAPI

from .db import database


@asynccontextmanager
async def lifespan(app: FastAPI):
    await startup()
    try:
        yield
    finally:
        await shutdown()
        flush_metrics()


app = FastAPI(lifespan=lifespan)


async def startup():
    await database.connect()


async def shutdown():
    await database.disconnect()


def flush_metrics():
    print("flushed")
