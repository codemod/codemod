from typing import Dict, List, get_origin


def is_list(annotation) -> bool:
    return annotation is List or get_origin(annotation) is list


def check(value: object) -> bool:
    return isinstance(value, Dict)
