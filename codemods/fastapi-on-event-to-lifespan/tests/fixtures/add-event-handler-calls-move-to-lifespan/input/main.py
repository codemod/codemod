from fastapi import FastAPI


async def open_pool():
    pass


def close_pool():
    pass


app = FastAPI()
app.add_event_handler("startup", open_pool)
app.add_event_handler("shutdown", close_pool)
