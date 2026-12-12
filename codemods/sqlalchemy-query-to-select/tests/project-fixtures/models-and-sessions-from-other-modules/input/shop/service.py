from sqlalchemy import func

from shop.db import Session
from shop.models import Order


def open_orders():
    return Session.query(Order).filter(Order.status == "open").all()


def open_count():
    return Session.query(func.count(Order.id)).filter(Order.status == "open").scalar()
