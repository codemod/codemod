from contextlib import asynccontextmanager

from fastapi import FastAPI


@asynccontextmanager
async def lifespan(app: FastAPI):
    await startup()
    yield


app = FastAPI(
    title="Orders",
    version="1.0",
    lifespan=lifespan,
)


async def startup():
    pass
