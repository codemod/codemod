class Outer3:
    class Inner3:
        def poke(self):
            return self


def f():
    d = Outer3.Inner3()
    d.poke()
    Outer3.Inner3().poke()
