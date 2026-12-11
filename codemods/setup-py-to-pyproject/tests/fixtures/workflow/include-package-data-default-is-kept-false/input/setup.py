from setuptools import setup

setup(
    name="tidy",
    version="1.2.0",
    packages=["tidy"],
    package_data={"": ["*.json"], "tidy": ["templates/*.html"]},
    zip_safe=False,
)
