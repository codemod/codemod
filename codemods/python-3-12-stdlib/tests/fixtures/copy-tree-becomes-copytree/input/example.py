import sys
from distutils.dir_util import copy_tree, mkpath


def install(source, target):
    mkpath(target)
    copy_tree(source, target)
    sys.stdout.write("installed\n")
