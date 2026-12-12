from distutils.dir_util import copy_tree


def install(source, target):
    copy_tree(source, target)
