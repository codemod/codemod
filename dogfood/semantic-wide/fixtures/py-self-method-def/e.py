class E:
    def run(self):
        return self.helper()

    def helper(self):
        return 1


def plain(e: E):
    return e.helper()
