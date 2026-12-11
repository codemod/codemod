from typing import List

from pydantic import BaseModel


class Tags(BaseModel):
    __root__: List[str]
