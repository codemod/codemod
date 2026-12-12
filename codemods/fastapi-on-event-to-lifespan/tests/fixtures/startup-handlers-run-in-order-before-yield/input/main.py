import logging

from fastapi import FastAPI

logger = logging.getLogger(__name__)

app = FastAPI(title="Inventory")


@app.on_event("startup")
async def connect_db():
    logger.info("connecting")


@app.on_event("startup")
def warm_cache():
    logger.info("warming")


@app.get("/")
def index():
    return {"ok": True}
