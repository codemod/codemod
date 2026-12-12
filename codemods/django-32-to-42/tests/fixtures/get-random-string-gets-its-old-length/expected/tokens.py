from django.utils.crypto import get_random_string


def new_tokens():
    return [
        get_random_string(12),
        get_random_string(12, allowed_chars="abc"),
        get_random_string(32),
    ]
