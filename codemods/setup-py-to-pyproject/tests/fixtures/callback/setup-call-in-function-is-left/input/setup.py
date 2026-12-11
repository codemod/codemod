from setuptools import setup


def run_setup(with_speedups):
    kwargs = {"name": "tidy", "version": "1.2.0"}
    if with_speedups:
        kwargs["ext_modules"] = []
    setup(**kwargs)


run_setup(True)
