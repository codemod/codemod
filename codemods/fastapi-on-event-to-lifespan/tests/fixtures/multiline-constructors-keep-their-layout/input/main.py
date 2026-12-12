from fastapi import FastAPI

app = FastAPI(
    title="Orders",
    version="1.0",
)


@app.on_event("startup")
async def startup():
    pass
