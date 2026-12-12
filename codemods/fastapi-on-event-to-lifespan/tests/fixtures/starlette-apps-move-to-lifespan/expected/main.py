from contextlib import asynccontextmanager

from starlette.applications import Starlette


@asynccontextmanager
async def lifespan(app: Starlette):
    try:
        yield
    finally:
        await shutdown()


app = Starlette(debug=True, lifespan=lifespan)


async def shutdown():
    pass
