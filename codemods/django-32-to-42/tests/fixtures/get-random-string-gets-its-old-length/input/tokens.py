from django.utils.crypto import get_random_string


def new_tokens():
    return [
        get_random_string(),
        get_random_string(allowed_chars="abc"),
        get_random_string(32),
    ]
