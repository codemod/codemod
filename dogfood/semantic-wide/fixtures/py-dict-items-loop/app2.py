from fields import Field


def run_values(obj, fs: list[Field]):
    for f in fs:
        f.serialize("x", obj)


def run_items(obj, fs: dict[str, Field]):
    for name, f in fs.items():
        f.serialize(name, obj)


def run_one(obj, f: Field):
    f.serialize("y", obj)
