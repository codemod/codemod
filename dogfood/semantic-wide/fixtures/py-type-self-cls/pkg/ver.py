class Ver:
    @staticmethod
    def bump(s):
        return s + 1

    @classmethod
    def check(cls, s):
        return s

    def via_local(self):
        cls = type(self)
        return cls.bump(cls.check(1))

    def via_direct(self):
        return type(self).bump(1)

    def via_dunder(self):
        return self.__class__.check(2)

    def via_self(self):
        return self.bump(self.check(3))
