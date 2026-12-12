__all__ = ["gettz", "Utc", "parsestr"]


class Utc:
    def name(self):
        return "UTC"


def __get_gettz():
    class GettzFunc:
        def __call__(self, name=None):
            return Utc()

    return GettzFunc()


gettz = __get_gettz()


class _Parser:
    def __call__(self, s):
        return self._parse(s)

    def _parse(self, s):
        return s


parsestr = _Parser()
