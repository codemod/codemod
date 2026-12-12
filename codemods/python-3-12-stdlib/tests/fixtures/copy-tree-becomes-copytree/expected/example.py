import os
import shutil
import sys


def install(source, target):
    os.makedirs(target, exist_ok=True)
    shutil.copytree(source, target, dirs_exist_ok=True)
    sys.stdout.write("installed\n")
