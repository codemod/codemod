from pydantic import validate_call


@validate_call
def repeat(text: str, times: int) -> str:
    return text * times
