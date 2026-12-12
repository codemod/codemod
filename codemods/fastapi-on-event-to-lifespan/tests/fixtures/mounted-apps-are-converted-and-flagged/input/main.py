from fastapi import FastAPI

api = FastAPI()
admin = FastAPI()
api.mount("/admin", admin)


@admin.on_event("startup")
async def startup():
    pass
