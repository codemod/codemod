import pkg
from pkg import Db


def via_module(path):
    db = pkg.Db()
    db.table(path).fill()


def via_name(path):
    db = Db()
    db.table(path).fill()
