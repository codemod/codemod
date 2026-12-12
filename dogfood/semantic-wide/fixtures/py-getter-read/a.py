class Box:
    @property
    def size(self):
        return 4

    def area(self):
        return self.size * 2


def use():
    box = Box()
    return box.size + box.area()
