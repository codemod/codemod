from starlette.applications import Starlette

app = Starlette(debug=True)


@app.on_event("shutdown")
async def shutdown():
    pass
