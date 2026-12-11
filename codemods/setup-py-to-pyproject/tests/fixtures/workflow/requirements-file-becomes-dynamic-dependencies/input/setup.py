from setuptools import setup

with open("requirements.txt") as f:
    requirements = f.read().splitlines()

setup(
    name="tidy",
    version="1.2.0",
    packages=["tidy"],
    install_requires=requirements,
)
