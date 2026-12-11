from setuptools import setup

setup(
    name="tidy",
    version="1.2.0",
    description="Tidy up text files",
    python_requires=">=3.10",
    install_requires=["click>=8"],
    packages=["tidy"],
)
