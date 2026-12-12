from distutils.cmd import Command
from distutils.command.build_py import build_py
from distutils.command.install import install
from distutils.core import Extension, setup


class BuildPy(build_py):
    pass


class Lint(Command):
    user_options = []


setup(
    name="example",
    ext_modules=[Extension("example._speedups", ["src/speedups.c"])],
    cmdclass={"build_py": BuildPy, "install": install, "lint": Lint},
)
