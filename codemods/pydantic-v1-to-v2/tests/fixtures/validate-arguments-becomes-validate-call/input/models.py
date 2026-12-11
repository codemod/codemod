from pydantic import validate_arguments


@validate_arguments
def repeat(text: str, times: int) -> str:
    return text * times
