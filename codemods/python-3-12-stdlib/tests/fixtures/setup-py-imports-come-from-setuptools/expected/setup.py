from setuptools import Command, Extension, setup
from setuptools.command.build_py import build_py
from distutils.command.install import install


class BuildPy(build_py):
    pass


class Lint(Command):
    user_options = []


setup(
    name="example",
    ext_modules=[Extension("example._speedups", ["src/speedups.c"])],
    cmdclass={"build_py": BuildPy, "install": install, "lint": Lint},
)
