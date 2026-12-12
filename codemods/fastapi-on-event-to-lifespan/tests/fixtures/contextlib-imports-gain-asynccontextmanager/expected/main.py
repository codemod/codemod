from contextlib import AsyncExitStack, asynccontextmanager, contextmanager

from fastapi import FastAPI


@asynccontextmanager
async def lifespan(app: FastAPI):
    await startup()
    yield


app = FastAPI(lifespan=lifespan)


async def startup():
    pass
