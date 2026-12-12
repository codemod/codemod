from contextlib import asynccontextmanager

from fastapi import FastAPI


async def open_pool():
    pass


def close_pool():
    pass


@asynccontextmanager
async def lifespan(app: FastAPI):
    await open_pool()
    try:
        yield
    finally:
        close_pool()


app = FastAPI(lifespan=lifespan)
