from fastapi import FastAPI


async def connect():
    pass


app = FastAPI(on_startup=[connect])


@app.on_event("shutdown")
async def shutdown():
    pass
