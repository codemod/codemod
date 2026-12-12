from app.main import app


@app.on_event("shutdown")
async def shutdown():
    pass
