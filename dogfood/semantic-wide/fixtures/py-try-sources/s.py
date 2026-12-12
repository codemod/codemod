def pre() -> int | None:
    return None


def run() -> int:
    return 1


def fix() -> int:
    return 2


def annotated():
    try:
        result: int | None
        result = pre()
        if result is None:
            result = run()
    except Exception:
        result = fix()
    return result


def plain():
    try:
        result = pre()
        if result is None:
            result = run()
    except Exception:
        result = fix()
    return result


def no_if():
    try:
        result = pre()
    except Exception:
        result = fix()
    return result


def ann_only():
    result: int | None
    result = pre()
    return result
