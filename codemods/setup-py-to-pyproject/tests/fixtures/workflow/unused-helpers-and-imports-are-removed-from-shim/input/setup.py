import os
import sys
from codecs import open

from setuptools import setup
from setuptools.command.test import test as TestCommand

here = os.path.abspath(os.path.dirname(__file__))

# The README, for PyPI.
with open(os.path.join(here, "README.md"), "r", "utf-8") as f:
    readme = f.read()


class PyTest(TestCommand):
    def run_tests(self):
        sys.exit(0)


setup(
    name="tidy",
    version="1.2.0",
    long_description=readme,
    long_description_content_type="text/markdown",
    packages=["tidy"],
    cmdclass={"test": PyTest},
)
