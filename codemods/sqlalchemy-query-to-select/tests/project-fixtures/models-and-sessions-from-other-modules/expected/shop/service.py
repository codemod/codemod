from sqlalchemy import func, select

from shop.db import Session
from shop.models import Order


def open_orders():
    return Session.scalars(select(Order).where(Order.status == "open")).all()


def open_count():
    return Session.execute(select(func.count(Order.id)).where(Order.status == "open")).scalar_one_or_none()
