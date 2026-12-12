from fastapi import FastAPI


def create_app() -> FastAPI:
    app = FastAPI(title="Factory")

    @app.on_event("startup")
    async def startup():
        app.state.ready = True

    return app
