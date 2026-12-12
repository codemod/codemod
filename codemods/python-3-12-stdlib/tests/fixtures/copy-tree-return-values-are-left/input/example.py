from distutils.dir_util import copy_tree


def install(source, target):
    copied = copy_tree(source, target)
    return len(copied)
