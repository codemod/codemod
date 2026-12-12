"""Settings read from the environment."""

import os


def strtobool(val):
    """Convert a string representation of truth to 1 or 0, as distutils.util.strtobool did."""
    val = val.lower()
    if val in ("y", "yes", "t", "true", "on", "1"):
        return 1
    if val in ("n", "no", "f", "false", "off", "0"):
        return 0
    raise ValueError("invalid truth value %r" % (val,))


DEBUG = bool(strtobool(os.environ.get("DEBUG", "false")))
