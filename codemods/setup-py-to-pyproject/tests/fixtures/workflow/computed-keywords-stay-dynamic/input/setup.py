import sys

from setuptools import setup

requires = ["click>=8"]
if sys.platform == "win32":
    requires.append("colorama")

setup(
    name="tidy",
    version="1.2.0",
    packages=["tidy"],
    install_requires=requires,
    classifiers=["Programming Language :: Python :: %s" % v for v in ("3.10", "3.11")],
)
