from setuptools import setup

setup(
    name="tidy",
    version="1.2.0",
    packages=["tidy"],
    install_requires=["click>=8"],
    extras_require={
        ':python_version < "3.11"': ["tomli"],
        "yaml": ["pyyaml"],
        'yaml:sys_platform == "win32"': ["colorama"],
    },
)
