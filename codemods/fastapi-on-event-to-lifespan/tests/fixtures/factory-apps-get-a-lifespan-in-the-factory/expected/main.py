from contextlib import asynccontextmanager

from fastapi import FastAPI


def create_app() -> FastAPI:
    @asynccontextmanager
    async def lifespan(app: FastAPI):
        await startup()
        yield

    app = FastAPI(title="Factory", lifespan=lifespan)

    async def startup():
        app.state.ready = True

    return app
