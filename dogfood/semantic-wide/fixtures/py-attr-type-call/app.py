class Err(Exception):
    def reraise(self):
        raise self


class State:
    def reset(self):
        pass


class R:
    def __init__(self, err_cls: type[Err] = Err):
        self.err_cls = err_cls

    @property
    def state(self) -> State:
        return State()

    def go(self):
        self.state.reset()
        e = self.err_cls()
        e.reraise()
        cls: type[Err] = Err
        f = cls()
        f.reraise()


import dataclasses


@dataclasses.dataclass(slots=True)
class DState:
    n: int = 0

    def reset(self) -> None:
        self.n = 0


@dataclasses.dataclass
class PState:
    n: int = 0

    def reset(self) -> None:
        self.n = 0


class R2:
    @property
    def ds(self) -> DState:
        return DState()

    @property
    def ps(self) -> PState:
        return PState()

    def go2(self):
        self.ds.reset()
        self.ps.reset()


import threading


class R3:
    def __init__(self):
        self._local = threading.local()

    @property
    def ls(self) -> DState:
        if not hasattr(self._local, "ls"):
            self._local.ls = DState()
        return self._local.ls  # type: ignore[no-any-return]

    def go3(self):
        self.ls.reset()


class R4:
    def __init__(self, err_obj: Err, err_cls: type[Err]):
        self.err_obj = err_obj
        self.err_cls = err_cls

    def go4(self):
        self.err_obj.reraise()
        self.err_cls().reraise()
