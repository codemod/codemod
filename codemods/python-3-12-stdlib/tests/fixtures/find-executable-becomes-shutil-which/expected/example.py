import os
import shutil


def docker():
    return shutil.which("docker")


def compose(path=os.defpath):
    return shutil.which("docker-compose", path=path)
