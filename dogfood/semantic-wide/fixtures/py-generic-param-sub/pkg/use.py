from typing import TypeVar
from .tree import Tree

T = TypeVar("T")


def visit(tree: Tree[T]):
    for sub in tree.walk():
        print(sub)
