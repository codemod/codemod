import re

from setuptools import find_packages, setup

with open("src/tidy/__init__.py") as f:
    version = re.search(r'__version__ = "(.*?)"', f.read()).group(1)

setup(
    name="tidy",
    version=version,
    package_dir={"": "src"},
    packages=find_packages("src"),
)
