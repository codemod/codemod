from setuptools import setup

with open("README.rst") as f:
    readme = f.read()


def main():
    setup(
        name="tidy",
        long_description=readme,
        use_scm_version={"write_to": "tidy/_version.py"},
    )


if __name__ == "__main__":
    main()
