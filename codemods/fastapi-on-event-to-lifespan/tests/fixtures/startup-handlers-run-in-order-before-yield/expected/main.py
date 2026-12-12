import logging
from contextlib import asynccontextmanager

from fastapi import FastAPI

logger = logging.getLogger(__name__)


@asynccontextmanager
async def lifespan(app: FastAPI):
    await connect_db()
    warm_cache()
    yield


app = FastAPI(title="Inventory", lifespan=lifespan)


async def connect_db():
    logger.info("connecting")


def warm_cache():
    logger.info("warming")


@app.get("/")
def index():
    return {"ok": True}
