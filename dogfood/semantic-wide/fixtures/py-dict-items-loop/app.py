from __future__ import annotations

import typing

if typing.TYPE_CHECKING:
    from fields import Field


class Schema:
    def __init__(self) -> None:
        self.dump_fields: dict[str, Field] = {}

    def run(self, obj):
        for name, field_obj in self.dump_fields.items():
            field_obj.serialize(name, obj)

    def run_typed(self, obj, fs: dict[str, Field]):
        for name, f in fs.items():
            f.serialize(name, obj)

    def run_values(self, obj, fs: list[Field]):
        for f in fs:
            f.serialize("x", obj)
