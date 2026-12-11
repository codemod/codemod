from setuptools import setup

setup(
    name="tidy",
    version="1.2.0",
    packages=["tidy"],
    entry_points={
        "console_scripts": ["tidy = tidy.cli:main"],
        "gui_scripts": ["tidy-gui = tidy.gui:run"],
        "flake8.extension": ["TDY = tidy.lint:Checker"],
    },
)
