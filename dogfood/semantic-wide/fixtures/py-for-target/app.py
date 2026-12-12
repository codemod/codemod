def last(path):
    attribute = path[0]
    for attribute in path[1:]:
        pass
    return attribute


def first(path):
    attribute = path[0]
    for x in path[1:]:
        attribute = x
    return attribute
