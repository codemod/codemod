from setuptools import Extension, setup
from setuptools.command.build_ext import build_ext


class BuildExt(build_ext):
    pass


setup(
    # The C speedups.
    ext_modules=[Extension("tidy._speedups", ["tidy/_speedups.c"])],
    cmdclass={"build_ext": BuildExt},
)
