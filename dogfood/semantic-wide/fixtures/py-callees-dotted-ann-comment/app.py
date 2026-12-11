import json


def with_comment() -> json.JSONDecoder:
    helper()  # note


def without_comment() -> json.JSONDecoder:
    helper()


def plain_ann_comment() -> int:
    helper()  # note


def helper():
    return 1


def with_param_ann(a: json.JSONDecoder):
    helper()
    # note
