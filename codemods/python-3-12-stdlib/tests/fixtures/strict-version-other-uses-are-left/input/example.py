from distutils.version import StrictVersion


def newest(versions):
    return str(max(versions, key=StrictVersion))
