import os
from distutils.spawn import find_executable


def docker():
    return find_executable("docker")


def compose(path=os.defpath):
    return find_executable("docker-compose", path)
