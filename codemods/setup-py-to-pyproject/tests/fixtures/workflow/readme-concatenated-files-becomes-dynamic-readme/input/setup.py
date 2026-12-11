import os

from setuptools import setup

here = os.path.dirname(os.path.abspath(__file__))


def read(*parts):
    with open(os.path.join(here, *parts)) as f:
        return f.read()


setup(
    name="tidy",
    version="1.2.0",
    long_description=read("README.rst") + "\n\n" + read("CHANGES.rst"),
    packages=["tidy"],
)
