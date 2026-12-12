from contextlib import asynccontextmanager

from fastapi import FastAPI

api = FastAPI()


@asynccontextmanager
async def lifespan(app: FastAPI):
    await startup()
    yield


admin = FastAPI(lifespan=lifespan)
api.mount("/admin", admin)


async def startup():
    pass
