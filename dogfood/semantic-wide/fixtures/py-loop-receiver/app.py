class App:
    def include(self, r):
        return r


apps = [App(), App()]
for app in apps:
    app.include(1)

single = App()
single.include(2)
