from fastapi import FastAPI

from .db import connect

app = FastAPI()
app.add_event_handler("startup", connect)
